pub mod err;

pub use err::{ParseErr, ReadErr};

use std::error::Error;

#[derive(Debug, Eq, PartialEq)]
pub struct Task {
    pub id: u32,
    pub description: String,
    pub level: u32,
}

#[derive(Debug, Eq, PartialEq)]
pub struct TodoList {
    pub title: String,
    pub tasks: Vec<Task>,
}

impl TodoList {
    pub fn get_todo(path: &str) -> Result<TodoList, Box<dyn Error>> {
        let content = std::fs::read_to_string(path).map_err(|e| {
            Box::new(ReadErr {
                child_err: Box::new(e),
            }) as Box<dyn Error>
        })?;

        let parsed = json::parse(&content).map_err(|e| {
            Box::new(ParseErr::Malformed(Box::new(e))) as Box<dyn Error>
        })?;

        let title = parsed["title"]
            .as_str()
            .unwrap_or("")
            .to_string();

        if !parsed["tasks"].is_array() {
            return Err(Box::new(ParseErr::Malformed(Box::new(
                std::io::Error::new(std::io::ErrorKind::InvalidData, "tasks is not an array"),
            ))) as Box<dyn Error>);
        }

        let mut tasks = Vec::new();
        for t in parsed["tasks"].members() {
            let id = t["id"].as_u32().ok_or_else(|| {
                Box::new(ParseErr::Malformed(Box::new(
                    std::io::Error::new(std::io::ErrorKind::InvalidData, "Invalid task id"),
                ))) as Box<dyn Error>
            })?;

            let description = t["description"].as_str().ok_or_else(|| {
                Box::new(ParseErr::Malformed(Box::new(
                    std::io::Error::new(std::io::ErrorKind::InvalidData, "Invalid task description"),
                ))) as Box<dyn Error>
            })?.to_string();

            let level = t["level"].as_u32().ok_or_else(|| {
                Box::new(ParseErr::Malformed(Box::new(
                    std::io::Error::new(std::io::ErrorKind::InvalidData, "Invalid task level"),
                ))) as Box<dyn Error>
            })?;

            tasks.push(Task {
                id,
                description,
                level,
            });
        }

        if tasks.is_empty() {
            return Err(Box::new(ParseErr::Empty) as Box<dyn Error>);
        }

        Ok(TodoList { title, tasks })
    }
}