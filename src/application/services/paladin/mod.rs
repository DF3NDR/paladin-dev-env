//! Paladin module
//!
//! This module contains use cases related to Paladin operations including
//! builders, execution services, and error handling.

pub mod error;
pub mod handoff_service;
pub mod middleware;
// D-21 (Phase 66, plan 66-19): the owner's one-request test through the production stack.
#[cfg(all(test, feature = "llm-openai"))]
mod no_resend_tests;
pub mod paladin_builder;
pub mod paladin_execution_service;
pub mod planning_service;
pub mod prompt_generation_service;
pub mod structured;
pub mod temperature_service;
pub mod vault_confined;
