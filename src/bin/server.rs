#[macro_use] extern crate rocket;

#[path = "../models.rs"]
mod models;
use models::Note;

use rocket::State;
use rocket::http::Status;
use rocket::serde::json::Json;
use std::sync::Mutex;

#[get("/notes")]
fn get_notes(notes: &State<Mutex<Vec<Note>>>) -> Json<Vec<Note>> {
    let notes = notes.lock().unwrap();
    Json(notes.clone())
}

#[post("/notes", data = "<new_note>")]
fn create_note(new_note: Json<Note>, notes: &State<Mutex<Vec<Note>>>) -> Json<Note> {
    let mut note = new_note.into_inner();
    let mut notes = notes.lock().unwrap();

    // Najde nejvyšší ID vzkazu a zvýší o 1
    let next_id = notes.iter().map(|n| n.id).max().unwrap_or(0) + 1;
    note.id = next_id;

    notes.push(note.clone());
    Json(note)
}

#[delete("/notes/<id>")]
fn delete_note(id: usize, notes: &State<Mutex<Vec<Note>>>) -> Status {
    let mut notes = notes.lock().unwrap();
    // Ponechá v poli jen vzkazy s různými ID
    let old_note_len = notes.len();
    notes.retain(|n| n.id != id);
    let deleted = notes.len() < old_note_len;

    // Vrací stavový kód příkazu
    if deleted {
        Status::Ok // 200
    } else {
        Status::NotFound // 404
    }
}

#[launch]
fn rocket() -> _ {
    rocket::build()
        .manage(Mutex::new(Vec::<Note>::new()))
        //.mount("/", routes![index])
        .mount("/api", routes![create_note, get_notes, delete_note])
}
