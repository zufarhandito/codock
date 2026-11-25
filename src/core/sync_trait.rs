//! Two-way productivity sync trait implemented by Google Tasks (`src/sync/tasks_api.rs`)
//! and a local no-op fallback (`LocalNoopSyncProvider`).
#![allow(dead_code)]

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalTaskList {
    pub list_id: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalTask {
    pub external_id: String,
    pub list_id: String,
    pub title: String,
    pub notes: Option<String>,
    pub due_iso: Option<String>,
    pub completed: bool,
    pub updated_at: Option<String>,
}

pub trait ProductivitySyncProvider {
    fn list_task_lists(&self) -> Result<Vec<ExternalTaskList>, String>;
    fn fetch_tasks(&self, list_id: &str) -> Result<Vec<ExternalTask>, String>;
    fn create_task(&self, list_id: &str, title: &str) -> Result<ExternalTask, String>;
    fn update_task(
        &self,
        list_id: &str,
        external_id: &str,
        title: &str,
        completed: bool,
    ) -> Result<ExternalTask, String>;
    fn mark_task_completed(&self, list_id: &str, external_id: &str) -> Result<(), String>;
    fn delete_task(&self, list_id: &str, external_id: &str) -> Result<(), String>;
}

/// Default no-op local provider used when offline or disconnected.
#[derive(Debug, Default)]
pub struct LocalNoopSyncProvider;

impl ProductivitySyncProvider for LocalNoopSyncProvider {
    fn list_task_lists(&self) -> Result<Vec<ExternalTaskList>, String> {
        Ok(Vec::new())
    }

    fn fetch_tasks(&self, _list_id: &str) -> Result<Vec<ExternalTask>, String> {
        Ok(Vec::new())
    }

    fn create_task(&self, list_id: &str, title: &str) -> Result<ExternalTask, String> {
        Ok(ExternalTask {
            external_id: String::new(),
            list_id: list_id.to_string(),
            title: title.to_string(),
            notes: None,
            due_iso: None,
            completed: false,
            updated_at: None,
        })
    }

    fn update_task(
        &self,
        list_id: &str,
        external_id: &str,
        title: &str,
        completed: bool,
    ) -> Result<ExternalTask, String> {
        Ok(ExternalTask {
            external_id: external_id.to_string(),
            list_id: list_id.to_string(),
            title: title.to_string(),
            notes: None,
            due_iso: None,
            completed,
            updated_at: None,
        })
    }

    fn mark_task_completed(&self, _list_id: &str, _external_id: &str) -> Result<(), String> {
        Ok(())
    }

    fn delete_task(&self, _list_id: &str, _external_id: &str) -> Result<(), String> {
        Ok(())
    }
}
