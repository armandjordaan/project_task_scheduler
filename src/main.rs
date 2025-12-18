use serde::Deserialize;
use std::error::Error;
use std::fs::File;
use std::io::BufReader;

#[derive(Deserialize, Debug)]
struct Contact {
    email: String,
    location: String,
}

#[derive(Deserialize, Debug)]
struct Project {
    id: u32,
    title: String,
    status: String,
}

#[derive(Deserialize, Debug)]
struct User {
    name: String,
    occupation: String,
    // Nested object
    contact: Contact,
    // Array of objects
    projects: Vec<Project>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let file = File::open("data.json")?;
    let reader = BufReader::new(file);

    // Deserialize the multi-level JSON
    let user: User = serde_json::from_reader(reader)?;

    // Accessing nested data
    println!("User: {}", user.name);
    println!("Email: {}", user.contact.email);

    // Iterating over the array
    println!("\nProjects:");
    for project in &user.projects {
        println!("- [{}] {} ({})", project.id, project.title, project.status);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_json_deserialization() {
        let json_data = include_str!("/testdata/user.json");

        let user: User = serde_json::from_str(json_data).expect("Should deserialize successfully");

        assert_eq!(user.name, "Armand");
        assert_eq!(user.contact.email, "armand@example.com");
        assert_eq!(user.projects.len(), 2);
        assert_eq!(user.projects[0].title, "Rust CLI");
        assert_eq!(user.projects[1].status, "In Progress");
    }
}
