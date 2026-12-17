use std::io::{stdin, stdout, Write};

struct Note {
    id: u32,
    title: String,
    content: String,
}

fn read(input: &mut String) {
    stdout().flush()
        .expect("Could not flush stdout");

    stdin().read_line(input)
        .expect("Could not read stdin");
}

fn main() {
    let mut notes: Vec<Note> = Vec::new();
    let mut next_id: u32 = 1;
    loop {
        println!("welcome to RustNotes!");
        println!("1. Create Note || 2. View Notes || 3. Delete Note || 4. Edit Note || 5. Exit");
        println!("your choice:");
        let mut choice = String::new();
        read(&mut choice);
        match choice.trim().parse::<u32>() {
            Ok(value) => {
                match value {
                    1 => {
                        let mut title = String::new();
                        let mut content = String::new();
                        println!("Title: ");
                        read(&mut title);
                        println!("Write what's in your mind: ");
                        read(&mut content);

                        let note = Note {
                            id: next_id,
                            title: title.trim().to_string(),
                            content: content.trim().to_string(),
                        };

                        notes.push(note);
                        next_id += 1;
                        for note in &notes {
                            println!("--------------------");
                            println!("ID: {}", note.id);
                            println!("Title: {}", note.title);
                            println!("Content: {}", note.content);
                        }
                        println!("Total Notes: {}", notes.len());
                    }
                    2 => {
                        if notes.is_empty() {
                            println!("No notes found!");
                        } else {
                            for note in &notes {
                                println!("--------------------");
                                println!("ID: {}", note.id);
                                println!("Title: {}", note.title);
                                println!("Content: {}", note.content);
                            }
                        }
                    }
                    3 =>{
                        if notes.is_empty() {
                            println!("No notes found!");
                        } else {
                            for note in &notes {
                                println!("--------------------");
                                println!("ID: {}", note.id);
                                println!("Title: {}", note.title);
                                println!("Content: {}", note.content);
                            }
                            println!("\n \n \n choose the id: ");
                            let mut deletechoice = String::new();
                            read(&mut deletechoice);
                            match deletechoice.trim().parse::<u32>() {
                                Ok(value) => {
                                    let index = notes.iter().position(|note| note.id == value);
                                    match index {
                                        Some(index) => {
                                            notes.remove(index);
                                            println!("Note deleted successfully!");
                                        }
                                        None => {
                                            println!("Note not found!");
                                        }
                                    }
                                }
                                Err(_) => {
                                    println!("Error: Could not parse ID");
                                }
                            }
                        }
                }
                4=>{
                    if notes.is_empty() {
                        println!("No notes found!");
                    } else {
                        for note in &notes {
                            println!("--------------------");
                            println!("ID: {}", note.id);
                            println!("Title: {}", note.title);
                            println!("Content: {}", note.content);
                        }
                        println!("\n \n \n choose the id: ");
                        let mut editchoice = String::new();
                        read(&mut editchoice);
                        match editchoice.trim().parse::<u32>() {
                            Ok(value) => {
                                let index = notes.iter().position(|note| note.id == value);
                                match index {
                                    Some(index) => {
                                        let note = &mut notes[index];
                                        println!("1. Edit Title || 2. Edit Content");
                                       let mut editwhat = String::new();
                                        read(&mut editwhat);
                                        match editwhat.trim().parse::<u32>() {
                                            Ok(value) => {
                                                match value {
                                                    1 => {
                                                        let mut title = String::new();
                                                        println!("New title: ");
                                                        read(&mut title);
                                                        note.title = title.trim().to_string();
                                                        println!("Title updated successfully!");
                                                        for note in &notes {
                                                            println!("--------------------");
                                                            println!("ID: {}", note.id);
                                                            println!("Title: {}", note.title);
                                                            println!("Content: {}", note.content);
                                                        }
                                                    }
                                                    2 =>
                                                        {
                                                            let mut content = String::new();
                                                            print!("new content: ");
                                                            read(&mut content);
                                                            note.content = content.trim().to_string();
                                                            println!("content updated successfully!");
                                                            for note in &notes {
                                                                println!("--------------------");
                                                                println!("ID: {}", note.id);
                                                                println!("Title: {}", note.title);
                                                                println!("Content: {}", note.content);
                                                            }
                                            }
                                                _ => {
                                                        println!("invalid number")
                                                    }
                                                }
                                            }
                                            Err(_) => {
                                                println!("Error: please use a number");
                                            }
                                        }
                                    }
                                    None => {
                                        println!("Note not found!");
                                    }
                                }
                            }
                            Err(_) => {
                                println!("Error: Could not parse ID");
                            }
                        }
                    }
                }
                5 => {
                        break;
                    }
                    _ =>
                        {
                            println!("Invalid choice!");
                        }
                }
            }
            Err(_) => {
                println!("Please enter a number!");
            }
        }
}


}