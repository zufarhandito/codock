//! Google Tasks v1 synchronous REST client implementing `ProductivitySyncProvider`.

use crate::core::sync_trait::{ExternalTask, ExternalTaskList, ProductivitySyncProvider};
use crate::sync::oauth::url_encode;
use serde::Deserialize;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct GoogleTasksClient {
    access_token: String,
}

impl GoogleTasksClient {
    pub fn new(access_token: impl Into<String>) -> Self {
        Self {
            access_token: access_token.into(),
        }
    }
}

#[derive(Debug, Deserialize)]
struct TaskListsResp {
    #[serde(default)]
    items: Vec<TaskListItem>,
}

#[derive(Debug, Deserialize)]
struct TaskListItem {
    id: String,
    #[serde(default)]
    title: String,
}

#[derive(Debug, Deserialize)]
struct TasksResp {
    #[serde(default)]
    items: Vec<GoogleTaskItem>,
}

#[derive(Debug, Deserialize)]
struct GoogleTaskItem {
    id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    due: Option<String>,
    #[serde(default)]
    status: String,
    #[serde(default)]
    updated: Option<String>,
}

fn convert_task(list_id: &str, item: GoogleTaskItem) -> ExternalTask {
    ExternalTask {
        external_id: item.id,
        list_id: list_id.to_string(),
        title: item.title,
        notes: item.notes,
        due_iso: item.due,
        completed: item.status == "completed",
        updated_at: item.updated,
    }
}

impl ProductivitySyncProvider for GoogleTasksClient {
    fn list_task_lists(&self) -> Result<Vec<ExternalTaskList>, String> {
        let resp = ureq::get("https://tasks.googleapis.com/tasks/v1/users/@me/lists")
            .set("Authorization", &format!("Bearer {}", self.access_token))
            .timeout(Duration::from_secs(15))
            .call()
            .map_err(|e| format!("Google Tasks lists failed: {e}"))?;
        let body: TaskListsResp = resp
            .into_json()
            .map_err(|e| format!("Google Tasks lists JSON failed: {e}"))?;
        Ok(body
            .items
            .into_iter()
            .map(|l| ExternalTaskList {
                list_id: l.id,
                title: if l.title.is_empty() {
                    "My Tasks".to_string()
                } else {
                    l.title
                },
            })
            .collect())
    }

    fn fetch_tasks(&self, list_id: &str) -> Result<Vec<ExternalTask>, String> {
        let url = format!(
            "https://tasks.googleapis.com/tasks/v1/lists/{}/tasks?showCompleted=true&showHidden=false&maxResults=100",
            url_encode(list_id)
        );
        let resp = ureq::get(&url)
            .set("Authorization", &format!("Bearer {}", self.access_token))
            .timeout(Duration::from_secs(15))
            .call()
            .map_err(|e| format!("Google Tasks fetch failed: {e}"))?;
        let body: TasksResp = resp
            .into_json()
            .map_err(|e| format!("Google Tasks JSON failed: {e}"))?;
        Ok(body
            .items
            .into_iter()
            .filter(|it| !it.title.trim().is_empty())
            .map(|it| convert_task(list_id, it))
            .collect())
    }

    fn create_task(&self, list_id: &str, title: &str) -> Result<ExternalTask, String> {
        let url = format!(
            "https://tasks.googleapis.com/tasks/v1/lists/{}/tasks",
            url_encode(list_id)
        );
        let resp = ureq::post(&url)
            .set("Authorization", &format!("Bearer {}", self.access_token))
            .timeout(Duration::from_secs(15))
            .send_json(serde_json::json!({
                "title": title,
                "status": "needsAction"
            }))
            .map_err(|e| format!("Google Task create failed: {e}"))?;
        let item: GoogleTaskItem = resp
            .into_json()
            .map_err(|e| format!("Google Task create JSON failed: {e}"))?;
        Ok(convert_task(list_id, item))
    }

    fn update_task(
        &self,
        list_id: &str,
        external_id: &str,
        title: &str,
        completed: bool,
    ) -> Result<ExternalTask, String> {
        let url = format!(
            "https://tasks.googleapis.com/tasks/v1/lists/{}/tasks/{}",
            url_encode(list_id),
            url_encode(external_id)
        );
        let status = if completed { "completed" } else { "needsAction" };
        let mut payload = serde_json::json!({
            "id": external_id,
            "title": title,
            "status": status,
        });
        if !completed {
            payload["completed"] = serde_json::Value::Null;
        }
        let resp = ureq::patch(&url)
            .set("Authorization", &format!("Bearer {}", self.access_token))
            .timeout(Duration::from_secs(15))
            .send_json(payload)
            .map_err(|e| format!("Google Task update failed: {e}"))?;
        let item: GoogleTaskItem = resp
            .into_json()
            .map_err(|e| format!("Google Task update JSON failed: {e}"))?;
        Ok(convert_task(list_id, item))
    }

    fn mark_task_completed(&self, list_id: &str, external_id: &str) -> Result<(), String> {
        let url = format!(
            "https://tasks.googleapis.com/tasks/v1/lists/{}/tasks/{}",
            url_encode(list_id),
            url_encode(external_id)
        );
        ureq::patch(&url)
            .set("Authorization", &format!("Bearer {}", self.access_token))
            .timeout(Duration::from_secs(15))
            .send_json(serde_json::json!({
                "status": "completed"
            }))
            .map_err(|e| format!("Google Task complete failed: {e}"))?;
        Ok(())
    }

    fn delete_task(&self, list_id: &str, external_id: &str) -> Result<(), String> {
        let url = format!(
            "https://tasks.googleapis.com/tasks/v1/lists/{}/tasks/{}",
            url_encode(list_id),
            url_encode(external_id)
        );
        let res = ureq::delete(&url)
            .set("Authorization", &format!("Bearer {}", self.access_token))
            .timeout(Duration::from_secs(15))
            .call();
        match res {
            Ok(_) => Ok(()),
            Err(ureq::Error::Status(404 | 410, _)) => Ok(()),
            Err(e) => Err(format!("Google Task delete failed: {e}")),
        }
    }
}
