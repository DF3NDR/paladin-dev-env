# Kubernetes Deployment Guide

This directory contains Kubernetes manifests for deploying Paladin in a production environment.

## `paladin-server` (HTTP API)

The [`server/`](server/) subdirectory holds a standalone deployment of the **`paladin-server`**
HTTP API (Milestone 12) — no Redis or object store required (agents are LLM + prompt only):

- [`server/deployment.yaml`](server/deployment.yaml) — Deployment with **liveness `/health`** +
  **readiness `/ready`** probes, read-only root FS, non-root, config mounted from the Secret.
- [`server/service.yaml`](server/service.yaml) — ClusterIP Service on port 80 → container `8080`.
- [`server/secret.yaml.example`](server/secret.yaml.example) — the Secret template carrying the whole
  `config.yml` (agent API, auth with literal API keys, docs) and the provider key.

```bash
# Build & load the image (or push to your registry and update the Deployment image:)
make docker-build-server   # tags paladin-server:latest and paladin-server:<workspace version>, the tag the manifests pull
kubectl apply -f k8s/namespace.yaml
cp k8s/server/secret.yaml.example k8s/server/secret.yaml   # paste literal API keys into its config.yml and the provider key (gitignored)
kubectl apply -f k8s/server/secret.yaml -f k8s/server/deployment.yaml -f k8s/server/service.yaml
# Probe:  kubectl -n paladin port-forward svc/paladin-server 8080:80  &&  curl localhost:8080/health
```

> **Scaling note:** the shipped server config (the `config.yml` key of `server/secret.yaml.example`)
> authenticates with static API keys, byte-identical in every pod, so horizontal scaling is safe
> with the shipped configuration. If you flip `http.auth.bearer_token.enabled: true`, do not scale past a
> single replica — that store is in-process and per-pod, so a token issued by one replica
> does not verify on another. See ADR-0041.

### Worker replicas (Platform API, v0.10)

- [`server/worker-deployment.yaml`](server/worker-deployment.yaml) — a `paladin-worker`
  Deployment (`replicas: 2`) running the SAME image as `server/deployment.yaml`, with
  `APP_RUN_STORE_BACKEND=postgres`, `APP_WAYPOINT_STORE_BACKEND=postgres`,
  `APP_WAYPOINT_STORE_POSTGRES_URL_ENV=PALADIN_RUN_DB_URL`, `APP_RUN_QUEUE_BACKEND=redis` and
  `APP_RUN_WORKER_CONCURRENCY=4` set so its pods drive `RunWorkerPool` against the durable run
  store and queue instead of serving API traffic. The run store needs the waypoint store: the
  server refuses to boot with one and not the other. No separate Service is needed — worker pods
  only consume work.

**Postgres is yours to provide.** No Postgres manifest ships here. `run-db-url` (below) must
point at a database you operate and the pods can reach; the run store and the waypoint store
both use it. Redis is the one `k8s/redis.yaml` creates, under the Service name `paladin-redis`.

Workers use **two Secrets and neither is the API's**. The worker pods never mount
`paladin-server-secrets` (it holds `http.auth.api_keys`, the admin keys); rotating it never
restarts or reconfigures a worker, and a leaked worker pod exposes no API key:

- `paladin-worker-secrets` (from [`server/worker-secret.yaml.example`](server/worker-secret.yaml.example))
  holds the worker's own `config.yml`, which has **no `http.auth` block**, and its own
  `openai-api-key`.
- `paladin-secrets` holds the shared `run-db-url` and `redis-url` connection strings.

The Deployment sets `PALADIN_SERVER_ROLE=worker`. With that role the server boots without any
`http.auth` credentials and answers **401 on every `/v1` route** (`/health` and `/ready` stay
open for the kubelet's probes); spend allowances are still enforced when a run is admitted.
Without the variable the role is `api`, which refuses to boot with auth enabled and no keys.
`scripts/check-worker-secrets.sh` fails the build if the worker manifests ever name the API
Secret, carry `http.auth`, or lose the role marker.

Apply order: create the Secrets and Redis first, then the Deployment (its pods stay `Pending`
until the Secrets they mount exist). Replace `CHANGE_ME` and `your-postgres-host` with the values
of your own database.

`paladin-secrets` needs the two keys `run-db-url` and `redis-url`. On a cluster that has no
`paladin-secrets` yet, create it:

```bash
kubectl -n paladin create secret generic paladin-secrets \
  --from-literal=run-db-url=postgres://paladin:CHANGE_ME@your-postgres-host:5432/paladin_runs \
  --from-literal=redis-url=redis://paladin-redis:6379
```

When the [Quick Start](#quick-start) already created `paladin-secrets`, `create` fails with
"already exists". Add the two keys to it instead; `patch` leaves its other keys as they are:

```bash
kubectl -n paladin patch secret paladin-secrets --type merge -p '{"stringData":{"run-db-url":"postgres://paladin:CHANGE_ME@your-postgres-host:5432/paladin_runs","redis-url":"redis://paladin-redis:6379"}}'
```

Then deploy Redis, the worker's own Secret and the workers:

```bash
kubectl apply -f k8s/redis.yaml
cp k8s/server/worker-secret.yaml.example k8s/server/worker-secret.yaml   # paste the worker's own provider key (gitignored)
kubectl apply -f k8s/server/worker-secret.yaml
kubectl apply -f k8s/server/worker-deployment.yaml
```

#### Accept runs on the API replicas (opt-in)

[`server/deployment.yaml`](server/deployment.yaml) is standalone: it sets no run store, so its
`/v1/runs` routes answer **501** and nothing reaches the workers. To accept runs there, add these
eight variables to the `env` list of its `paladin-server` container, with the same values as the
worker Deployment:

```yaml
            - name: APP_RUN_STORE_BACKEND
              value: "postgres"
            - name: APP_RUN_STORE_URL_ENV
              value: "PALADIN_RUN_DB_URL"
            - name: PALADIN_RUN_DB_URL
              valueFrom:
                secretKeyRef:
                  name: paladin-secrets
                  key: run-db-url
            - name: APP_RUN_QUEUE_BACKEND
              value: "redis"
            - name: APP_RUN_QUEUE_URL_ENV
              value: "PALADIN_REDIS_URL"
            - name: PALADIN_REDIS_URL
              valueFrom:
                secretKeyRef:
                  name: paladin-secrets
                  key: redis-url
            - name: APP_WAYPOINT_STORE_BACKEND
              value: "postgres"
            - name: APP_WAYPOINT_STORE_POSTGRES_URL_ENV
              value: "PALADIN_RUN_DB_URL"
```

The API pods then run a worker pool too: a server with a run store both accepts runs and executes
them.

> **Auth token store, revisited for a worker/API split.** Running `paladin-worker` pods
> alongside multiple `paladin-server` API replicas does not change ADR-0041's scope: the
> in-process bearer-token store is still per-pod. The worker Deployment above never serves
> the `/v1` auth-gated routes at all (it has no reason to — it only dequeues), so it carries
> no new exposure; the existing guidance for `paladin-server` (static API keys are safe to
> scale, `bearer_token.enabled: true` is not, past one replica) is unchanged. See
> [Queue / Worker (Distributed)](../docs/src/deployment-topologies/queue-worker.md) for the
> full producer/worker-replica topology writeup.

## Quick Start

### Prerequisites

- Kubernetes cluster (1.24+)
- `kubectl` configured
- Docker registry access (for custom images)

### 1. Create Namespace

```bash
kubectl apply -f k8s/namespace.yaml
```

### 2. Create Secrets

Copy the example secret and fill in your API keys:

```bash
cp k8s/secret.yaml.example k8s/secret.yaml

# Edit secret.yaml with your actual API keys (base64 encoded)
# To encode: echo -n "your-api-key" | base64

kubectl apply -f k8s/secret.yaml
```

### Renamed in Phase 45

The object-store manifest formerly shipped in this directory as `minio.yaml` is now `rustfs.yaml` (ADR-0055); the store-side secret keys are now `RUSTFS_ACCESS_KEY`/`RUSTFS_SECRET_KEY`; on an existing cluster delete the old store with `kubectl delete deployment,service -n paladin -l app=minio` before applying `rustfs.yaml`.

### 3. Deploy Dependencies

```bash
# Redis (for queue management)
kubectl apply -f k8s/redis.yaml

# RustFS (S3-compatible object storage; single-node reference/smoke manifest, not HA)
kubectl apply -f k8s/rustfs.yaml

# Wait for dependencies to be ready
kubectl wait --for=condition=ready pod -l app=redis -n paladin --timeout=120s
kubectl wait --for=condition=ready pod -l app=rustfs -n paladin --timeout=120s
```

### 4. Deploy Paladin

```bash
# Apply configuration
kubectl apply -f k8s/configmap.yaml

# Deploy Paladin
kubectl apply -f k8s/deployment.yaml
kubectl apply -f k8s/service.yaml

# Wait for Paladin to be ready
kubectl wait --for=condition=ready pod -l app=paladin -n paladin --timeout=180s
```

### 5. Verify Deployment

```bash
# Check pod status
kubectl get pods -n paladin

# Check logs
kubectl logs -l app=paladin -n paladin --tail=50

# Test health endpoint
kubectl port-forward -n paladin svc/paladin 8080:80
curl http://localhost:8080/health
```

## Configuration

### Environment Variables

Paladin configuration is managed through ConfigMap and Secrets:

- **ConfigMap** (`k8s/configmap.yaml`): Non-sensitive configuration
- **Secrets** (`k8s/secret.yaml`): API keys and sensitive data

### Resource Limits

Default resource allocation (per pod):

```yaml
requests:
  cpu: "500m"      # 0.5 CPU cores
  memory: "256Mi"  # 256 MB RAM
limits:
  cpu: "2000m"     # 2 CPU cores
  memory: "512Mi"  # 512 MB RAM
```

Adjust based on workload:

```bash
kubectl edit deployment paladin -n paladin
# Modify resources.requests and resources.limits
```

### Scaling

#### Horizontal Scaling

Safe with the `paladin-server` shipped configuration — authentication is by static API keys
in the `config.yml` Secret, byte-identical in every pod. **Not** safe while
`http.auth.bearer_token.enabled: true` in the `config.yml` key of [`server/secret.yaml.example`](server/secret.yaml.example):
that store is in-process and per-pod, so a token issued by one replica does not verify on
another. Pin to a single replica if you enable it, until the shared-store implementation
exists (ADR-0041).

```bash
# Scale to 5 replicas
kubectl scale deployment paladin -n paladin --replicas=5

# Auto-scaling (requires metrics-server)
kubectl autoscale deployment paladin -n paladin \
  --min=3 --max=10 --cpu-percent=70
```

#### Vertical Scaling

Edit deployment resource requests/limits:

```bash
kubectl edit deployment paladin -n paladin
```

## Health Checks

Paladin includes three types of probes:

- **Liveness Probe**: Restarts container if unhealthy (30s interval)
- **Readiness Probe**: Removes from service if not ready (10s interval)
- **Startup Probe**: Gives 30s for application startup

Health check endpoints:
- `/health` - Overall health status
- `/ready` - Readiness status

## Graceful Shutdown

Both `server/deployment.yaml` and `deployment.yaml` set
`terminationGracePeriodSeconds: 60` on the pod spec (HITL-04, D-23). **The rule: set
`terminationGracePeriodSeconds` to at least twice the configured
`APP_ENGINE_SHUTDOWN_GRACE_SECS`.** 60 is 2x the 30-second default — if you tune the grace
window via the env var below, raise `terminationGracePeriodSeconds` to match, or the
kubelet's SIGKILL deadline can fire while the process is still mid-drain.

Two env vars, both read by `EngineConfig` (`src/config/engine.rs`), control the wait:

- `APP_ENGINE_SHUTDOWN_GRACE_SECS` (default `30`) — how long the process waits, after
  SIGTERM/SIGINT, for in-flight superstep runs to finish before giving up on the
  stragglers.
- `APP_ENGINE_GRACEFUL_SHUTDOWN` (default `true`) — set to `false` to restore the legacy
  no-wait behavior: the process exits immediately on SIGTERM/SIGINT without waiting for
  any in-flight run to drain.

On SIGTERM, an operator observes one of two outcomes per in-flight run: it finishes
inside the grace window and its Waypoint records completion normally, or it is still
running at the deadline, in which case it is aborted, its `NodeExecutionRecord` reads
`Skipped { reason: "shutdown" }`, and its node id is re-listed in the Halted Waypoint's
vanguard so `resume`/`WarEngine::resume` re-runs it exactly once on the next process
start — no work silently vanishes.

## Monitoring

### Prometheus Metrics

Paladin exposes Prometheus metrics on port 9090:

```bash
# Port forward metrics endpoint
kubectl port-forward -n paladin svc/paladin-metrics 9090:9090

# Scrape metrics
curl http://localhost:9090/metrics
```

### Logs

```bash
# Stream logs from all Paladin pods
kubectl logs -f -l app=paladin -n paladin

# View logs from specific pod
kubectl logs -n paladin paladin-<pod-id>

# View logs with timestamps
kubectl logs -n paladin -l app=paladin --timestamps=true
```

## Troubleshooting

### Pod Not Starting

```bash
# Check pod events
kubectl describe pod -l app=paladin -n paladin

# Check logs
kubectl logs -l app=paladin -n paladin --tail=100

# Common issues:
# - Missing secrets: kubectl get secret paladin-secrets -n paladin
# - Image pull errors: Check imagePullPolicy and registry access
# - Resource constraints: Check node capacity
```

### High Memory Usage

```bash
# Check current memory usage
kubectl top pod -l app=paladin -n paladin

# Review configuration
kubectl get configmap paladin-config -n paladin -o yaml

# Adjust Garrison max_entries to reduce memory
kubectl edit configmap paladin-config -n paladin
# Then restart pods:
kubectl rollout restart deployment paladin -n paladin
```

### Connection Issues to Redis/RustFS

```bash
# Verify Redis is running
kubectl get pods -l app=redis -n paladin
kubectl logs -l app=redis -n paladin

# Verify RustFS is running (it logs mostly to files at `warn`, so the pod log is thin)
kubectl get pods -l app=rustfs -n paladin
kubectl logs -l app=rustfs -n paladin

# Test connectivity from Paladin pod
kubectl exec -it -n paladin <paladin-pod> -- sh
# nc -zv paladin-redis 6379
# nc -zv paladin-rustfs 9000
```

### Performance Issues

```bash
# Check resource usage
kubectl top pod -n paladin

# Check for throttling
kubectl describe pod -l app=paladin -n paladin | grep -A 5 "Limits\\|Requests"

# Review metrics
kubectl port-forward -n paladin svc/paladin-metrics 9090:9090
curl http://localhost:9090/metrics | grep paladin_
```

## Production Best Practices

### 1. Use Persistent Volumes

For production, replace `emptyDir` with PersistentVolumeClaims:

```yaml
volumes:
  - name: data
    persistentVolumeClaim:
      claimName: paladin-data
```

### 2. Configure Ingress

Example NGINX Ingress:

```yaml
apiVersion: networking.k8s.io/v1
kind: Ingress
metadata:
  name: paladin
  namespace: paladin
  annotations:
    cert-manager.io/cluster-issuer: letsencrypt-prod
spec:
  ingressClassName: nginx
  tls:
    - hosts:
        - paladin.yourdomain.com
      secretName: paladin-tls
  rules:
    - host: paladin.yourdomain.com
      http:
        paths:
          - path: /
            pathType: Prefix
            backend:
              service:
                name: paladin
                port:
                  number: 80
```

### 3. Use External Secrets

For production, use External Secrets Operator or similar:

```bash
# Install External Secrets Operator
helm repo add external-secrets https://charts.external-secrets.io
helm install external-secrets external-secrets/external-secrets -n external-secrets-system --create-namespace

# See k8s/secret.yaml.example for ExternalSecret configuration
```

### 4. Enable Network Policies

```yaml
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: paladin
  namespace: paladin
spec:
  podSelector:
    matchLabels:
      app: paladin
  policyTypes:
    - Ingress
    - Egress
  ingress:
    - from:
        - namespaceSelector:
            matchLabels:
              name: ingress-nginx
      ports:
        - protocol: TCP
          port: 8080
  egress:
    - to:
        - podSelector:
            matchLabels:
              app: redis
      ports:
        - protocol: TCP
          port: 6379
    - to:
        - podSelector:
            matchLabels:
              app: rustfs
      ports:
        - protocol: TCP
          port: 9000
    - to:  # Allow external LLM API access
        - namespaceSelector: {}
      ports:
        - protocol: TCP
          port: 443
```

### 5. Configure Pod Disruption Budget

```yaml
apiVersion: policy/v1
kind: PodDisruptionBudget
metadata:
  name: paladin
  namespace: paladin
spec:
  minAvailable: 2
  selector:
    matchLabels:
      app: paladin
```

### 6. Use HPA (Horizontal Pod Autoscaler)

```yaml
apiVersion: autoscaling/v2
kind: HorizontalPodAutoscaler
metadata:
  name: paladin
  namespace: paladin
spec:
  scaleTargetRef:
    apiVersion: apps/v1
    kind: Deployment
    name: paladin
  minReplicas: 3
  maxReplicas: 10
  metrics:
    - type: Resource
      resource:
        name: cpu
        target:
          type: Utilization
          averageUtilization: 70
    - type: Resource
      resource:
        name: memory
        target:
          type: Utilization
          averageUtilization: 80
```

## Cleanup

```bash
# Delete all Paladin resources
kubectl delete -f k8s/

# Or delete namespace (removes everything)
kubectl delete namespace paladin
```

## Additional Resources

- [Kubernetes Documentation](https://kubernetes.io/docs/)
- [Kubectl Cheat Sheet](https://kubernetes.io/docs/reference/kubectl/cheatsheet/)
- [Paladin Performance Tuning](../docs/operations/performance-tuning.md)
- [Paladin Operations Guide](../docs/operations/operations-guide.md)
