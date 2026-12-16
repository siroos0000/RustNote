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
    loop {
        println!("welcome to RustNotes!");
        println!("1. Create Note || 2. View Notes || 3. Exit");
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
                            id: (notes.len() + 1) as u32,
                            title: title.trim().to_string(),
                            content: content.trim().to_string(),
                        };

                        notes.push(note);

                        for note in &notes {
                            println!("--------------------");
                            println!("ID: {}", note.id);
                            println!("Title: {}", note.title);
                            println!("Content: {}", note.content);
                        }
                        println!("Total Notes: {}", notes.len());
                    }
                    2 =>{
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
                    3 => {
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