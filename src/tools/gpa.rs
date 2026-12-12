use super::{Tool, parse};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub struct Gpa;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    courses: Vec<Course>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Course {
    name: String,
    credits: f64,
    grade: String,
}

#[derive(Serialize)]
struct Grade {
    name: String,
    credits: f64,
    points: f64,
}

#[derive(Serialize)]
struct Output {
    weighted_gpa: f64,
    total_credits: f64,
    courses: Vec<Grade>,
}

impl Tool for Gpa {
    fn name(&self) -> &'static str {
        "calculate_gpa"
    }
    fn description(&self) -> &'static str {
        "Calculate credit-weighted GPA on a 4.0 scale using letter grades A+ through F. Ask for missing credits or grades."
    }
    fn parameters(&self) -> Value {
        json!({"type":"object","additionalProperties":false,"required":["courses"],"properties":{
            "courses":{"type":"array","minItems":1,"maxItems":30,"items":{"type":"object",
                "additionalProperties":false,"required":["name","credits","grade"],"properties":{
                    "name":{"type":"string"},"credits":{"type":"number"},"grade":{"type":"string"}
                }}}
        }})
    }
    fn execute(&self, raw: &str) -> Result<Value> {
        let input: Input = parse(raw)?;
        ensure!(
            (1..=30).contains(&input.courses.len()),
            "Provide 1 to 30 courses"
        );
        let mut courses = Vec::new();
        for course in input.courses {
            ensure!(
                !course.name.trim().is_empty(),
                "Course name cannot be blank"
            );
            ensure!(
                course.credits > 0.0 && course.credits <= 100.0,
                "Credits must be greater than 0 and at most 100"
            );
            let points = match course.grade.trim().to_ascii_uppercase().as_str() {
                "A+" | "A" => 4.0,
                "A-" => 3.7,
                "B+" => 3.3,
                "B" => 3.0,
                "B-" => 2.7,
                "C+" => 2.3,
                "C" => 2.0,
                "C-" => 1.7,
                "D+" => 1.3,
                "D" => 1.0,
                "D-" => 0.7,
                "F" => 0.0,
                _ => anyhow::bail!(
                    "Unsupported grade for {}. Use a letter grade A+ through F",
                    course.name
                ),
            };
            courses.push(Grade {
                name: course.name,
                credits: course.credits,
                points,
            });
        }
        let total_credits: f64 = courses.iter().map(|course| course.credits).sum();
        let weighted_points: f64 = courses
            .iter()
            .map(|course| course.credits * course.points)
            .sum();
        Ok(serde_json::to_value(Output {
            weighted_gpa: (100.0 * weighted_points / total_credits).round() / 100.0,
            total_credits,
            courses,
        })?)
    }
}
