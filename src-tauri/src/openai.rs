use crate::models::{Task, TaskBreakdown, TaskUpsert};
use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Clone)]
pub struct OpenAiService {
    client: Client,
    api_key: Option<String>,
    model: String,
}

impl OpenAiService {
    pub fn from_env() -> Self {
        Self {
            client: Client::new(),
            api_key: std::env::var("OPENAI_API_KEY").ok(),
            model: "gpt-4.1-mini".to_string(),
        }
    }

    pub async fn parse_capture(&self, raw_text: &str) -> Result<Vec<TaskUpsert>> {
        if self.api_key.is_none() {
            return Ok(Vec::new());
        }

        let schema = serde_json::json!({
          "type": "object",
          "properties": {
            "tasks": {
              "type": "array",
              "items": {
                "type": "object",
                "properties": {
                  "title": { "type": "string" },
                  "summary": { "type": "string" },
                  "priority": { "type": "integer", "minimum": 1, "maximum": 5 },
                  "urgency": { "type": "integer", "minimum": 1, "maximum": 5 },
                  "effort": { "type": "integer", "minimum": 1, "maximum": 5 },
                  "project": { "type": "string" },
                  "dependencies": { "type": "string" },
                  "suggestedNextAction": { "type": "string" },
                  "dueDate": { "type": ["string", "null"] },
                  "status": { "type": "string", "enum": ["inbox", "active", "waiting", "done"] }
                },
                "required": ["title", "summary", "priority", "urgency", "effort", "project", "dependencies", "suggestedNextAction", "dueDate", "status"],
                "additionalProperties": false
              }
            }
          },
          "required": ["tasks"],
          "additionalProperties": false
        });

        let prompt = format!(
            "Convert raw work input into concrete task items. Keep tasks actionable and concise. Raw input: {}",
            raw_text
        );

        let request = serde_json::json!({
          "model": self.model,
          "input": [
            {"role": "system", "content": "You are a productivity assistant. Return valid JSON only. Urgent partner/client/customer/vendor tickets must be prioritized above internal tickets."},
            {"role": "user", "content": prompt}
          ],
          "text": {
            "format": {
              "type": "json_schema",
              "name": "task_extraction",
              "schema": schema,
              "strict": true
            }
          }
        });

        let api_key = self.api_key.clone().unwrap_or_default();
        let response = self
            .client
            .post("https://api.openai.com/v1/responses")
            .bearer_auth(api_key)
            .json(&request)
            .send()
            .await?
            .error_for_status()?;

        let payload: ResponsesPayload = response.json().await?;
        let parsed = payload.output_text()?;
        let extracted: ExtractedTasks = serde_json::from_str(&parsed)?;

        Ok(extracted
            .tasks
            .into_iter()
            .map(|task| TaskUpsert {
                title: task.title,
                summary: task.summary,
                priority: task.priority,
                urgency: task.urgency,
                effort: task.effort,
                project: task.project,
                dependencies: task.dependencies,
                suggested_next_action: task.suggested_next_action,
                due_date: task.due_date,
                status: crate::models::TaskStatus::from_str(&task.status),
            })
            .collect())
    }

    pub async fn break_down_task(&self, task: &Task) -> Result<TaskBreakdown> {
        if self.api_key.is_none() {
            return Ok(TaskBreakdown { tasks: vec![] });
        }

        let prompt = format!(
            "Break this task into up to 3 smaller actionable steps with same project context: {} -- {}",
            task.title, task.summary
        );

        let parsed = self.simple_json_response(&prompt).await?;
        let extracted: ExtractedTasks = serde_json::from_str(&parsed)?;

        let tasks = extracted
            .tasks
            .into_iter()
            .map(|item| TaskUpsert {
                title: item.title,
                summary: item.summary,
                priority: item.priority,
                urgency: item.urgency,
                effort: item.effort,
                project: if item.project.trim().is_empty() {
                    task.project.clone()
                } else {
                    item.project
                },
                dependencies: item.dependencies,
                suggested_next_action: item.suggested_next_action,
                due_date: item.due_date,
                status: crate::models::TaskStatus::Active,
            })
            .collect();

        Ok(TaskBreakdown { tasks })
    }

    async fn simple_json_response(&self, prompt: &str) -> Result<String> {
        let request = serde_json::json!({
            "model": self.model,
            "input": [
                {"role": "system", "content": "Return JSON with a top-level `tasks` array. Partner/client/customer/vendor work should be prioritized over internal work."},
                {"role": "user", "content": prompt}
            ]
        });
        let api_key = self.api_key.clone().unwrap_or_default();
        let response = self
            .client
            .post("https://api.openai.com/v1/responses")
            .bearer_auth(api_key)
            .json(&request)
            .send()
            .await?
            .error_for_status()?;

        let payload: ResponsesPayload = response.json().await?;
        payload.output_text()
    }
}

#[derive(Debug, Deserialize)]
struct ResponsesPayload {
    output: Vec<OutputBlock>,
}

impl ResponsesPayload {
    fn output_text(self) -> Result<String> {
        for block in self.output {
            for content in block.content {
                if let Some(text) = content.text {
                    return Ok(text);
                }
            }
        }
        anyhow::bail!("No output text returned")
    }
}

#[derive(Debug, Deserialize)]
struct OutputBlock {
    content: Vec<OutputContent>,
}

#[derive(Debug, Deserialize)]
struct OutputContent {
    text: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExtractedTasks {
    tasks: Vec<ExtractedTask>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExtractedTask {
    title: String,
    summary: String,
    priority: i64,
    urgency: i64,
    effort: i64,
    project: String,
    dependencies: String,
    suggested_next_action: String,
    due_date: Option<String>,
    status: String,
}
