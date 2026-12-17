
use std::io::{stdin, stdout, Write};
use serde::{Deserialize, Serialize};

// ==================== STRUCT ====================

#[derive(Serialize, Deserialize)]
struct Note {
    id: u32,
    title: String,
    content: String,
}

fn read(input: &mut String) {
    stdout()
        .flush()
        .expect("Could not flush stdout");

    stdin()
        .read_line(input)
        .expect("Could not read stdin");
}

fn save_notes(notes: &[Note]) {
    let json = match serde_json::to_string_pretty(notes) {
        Ok(json) => json,
        Err(error) => {
            println!("Serialization error: {}", error);
            return;
        }
    };

    match std::fs::write("notes.json", json) {
        Ok(_) => println!("Notes saved successfully!"),
        Err(error) => println!("Could not save notes: {}", error),
    }
}

fn load_notes() -> Vec<Note> {
    match std::fs::read_to_string("notes.json") {
        Ok(data) => {
            match serde_json::from_str::<Vec<Note>>(&data) {
                Ok(notes) => {
                    println!("Notes loaded successfully!");
                    notes
                }
                Err(error) => {
                    println!("JSON error: {}", error);
                    Vec::new()
                }
            }
        }

        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            println!("No saved notes found. Starting fresh!");
            Vec::new()
        }

        Err(error) => {
            println!("Could not read notes: {}", error);
            Vec::new()
        }
    }
}

fn view_notes(notes: &[Note]) {
    if notes.is_empty() {
        println!("No notes found!");
        return;
    }

    for note in notes {
        println!("--------------------");
        println!("ID: {}", note.id);
        println!("Title: {}", note.title);
        println!("Content: {}", note.content);
    }

    println!("Total Notes: {}", notes.len());
}
fn create_note(notes: &mut Vec<Note>, next_id: &mut u32) {
    let mut title = String::new();
    let mut content = String::new();

    print!("Title: ");
    read(&mut title);

    print!("Write what's in your mind: ");
    read(&mut content);

    let note = Note {
        id: *next_id,
        title: title.trim().to_string(),
        content: content.trim().to_string(),
    };

    notes.push(note);

    *next_id += 1;

    println!("Note created successfully!");

    save_notes(notes);
}


fn delete_note(notes: &mut Vec<Note>) {
    if notes.is_empty() {
        println!("No notes found!");
        return;
    }

    view_notes(notes);

    print!("Choose the ID to delete: ");

    let mut input = String::new();
    read(&mut input);

    let id = match input.trim().parse::<u32>() {
        Ok(id) => id,
        Err(_) => {
            println!("Invalid ID!");
            return;
        }
    };

    let index = match notes.iter().position(|note| note.id == id) {
        Some(index) => index,
        None => {
            println!("Note not found!");
            return;
        }
    };

    notes.remove(index);

    println!("Note deleted successfully!");

    save_notes(notes);
}


fn edit_note(notes: &mut Vec<Note>) {
    if notes.is_empty() {
        println!("No notes found!");
        return;
    }

    view_notes(notes);

    print!("Choose the ID to edit: ");

    let mut input = String::new();
    read(&mut input);

    let id = match input.trim().parse::<u32>() {
        Ok(id) => id,
        Err(_) => {
            println!("Invalid ID!");
            return;
        }
    };

    let index = match notes.iter().position(|note| note.id == id) {
        Some(index) => index,
        None => {
            println!("Note not found!");
            return;
        }
    };
    println!("1. Edit Title");
    println!("2. Edit Content");
    print!("Your choice: ");

    let mut choice = String::new();
    read(&mut choice);

    let note = &mut notes[index];

    match choice.trim().parse::<u32>() {
        Ok(1) => {
            let mut title = String::new();

            print!("New title: ");
            read(&mut title);

            note.title = title.trim().to_string();

            println!("Title updated successfully!");

            save_notes(notes);
        }

        Ok(2) => {
            let mut content = String::new();

            print!("New content: ");
            read(&mut content);

            note.content = content.trim().to_string();

            println!("Content updated successfully!");

            save_notes(notes);
        }

        Ok(_) => println!("Invalid number!"),

        Err(_) => println!("Please enter a number!"),
    }
}
fn main() {
    let mut notes: Vec<Note> = load_notes();

    let mut next_id = notes
        .iter()
        .map(|note| note.id)
        .max()
        .unwrap_or(0)
        .saturating_add(1);

    loop {
        println!("\n========== RustNotes ==========");
        println!("1. Create Note");
        println!("2. View Notes");
        println!("3. Delete Note");
        println!("4. Edit Note");
        println!("5. Exit");

        print!("Your choice: ");

        let mut choice = String::new();
        read(&mut choice);

        match choice.trim().parse::<u32>() {
            Ok(1) => create_note(&mut notes, &mut next_id),

            Ok(2) => view_notes(&notes),

            Ok(3) => delete_note(&mut notes),

            Ok(4) => edit_note(&mut notes),

            Ok(5) => {
                println!("Goodbye!");
                break;
            }

            Ok(_) => println!("Invalid choice!"),

            Err(_) => println!("Please enter a number!"),
        }
    }
}
