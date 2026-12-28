#[macro_use]
extern crate rocket;

#[path = "../models.rs"]
mod models;
use models::Note;
use rocket::request::{FromRequest, Outcome, Request};
use std::env;
use rocket::http::Status;
use rocket::serde::json::Json;
use rocket::{Build, Rocket, State};
use rusqlite::{params, Connection};
use std::sync::Mutex;

// Struktura reprezentující ověřeného admina
struct AdminKey;

// Obal pro databázové spojení ve stavu Rocketu
struct DbConn(Mutex<Connection>);

#[rocket::async_trait]
impl<'r> FromRequest<'r> for AdminKey {
    type Error = ();

    async fn from_request(req: &'r Request<'_>) -> Outcome<Self, Self::Error> {
        // Načte očekávaný tajný klíč z proměnné ADMIN_KEY na serveru
        let expected_key = match env::var("ADMIN_KEY") {
            Ok(key) if !key.is_empty() => key,
            _ => return Outcome::Error((Status::InternalServerError, ())),
        };

        // Zkontroluje hlavičku X-Admin-Key v příchozím požadavku
        match req.headers().get_one("X-Admin-Key") {
            Some(key) if key == expected_key => Outcome::Success(AdminKey),
            _ => Outcome::Error((Status::Unauthorized, ())),
        }
    }
}

// READ: Načtení všech poznámek
#[get("/notes")]
fn get_notes(db: &State<DbConn>) -> Result<Json<Vec<Note>>, Status> {
    let conn = db.0.lock().map_err(|_| Status::InternalServerError)?;

    let mut stmt = conn
        .prepare("SELECT id, title, author, content FROM notes")
        .map_err(|_| Status::InternalServerError)?;

    let note_iter = stmt
        .query_map([], |row| {
            let id: i64 = row.get(0)?;
            Ok(Note {
                id: id as usize,
                title: row.get(1)?,
                author: row.get(2)?,
                content: row.get(3)?,
            })
        })
        .map_err(|_| Status::InternalServerError)?;

    let mut notes = Vec::new();
    for note in note_iter {
        notes.push(note.map_err(|_| Status::InternalServerError)?);
    }

    Ok(Json(notes))
}

// CREATE: Vytvoření nové poznámky
#[post("/notes", data = "<new_note>")]
fn create_note(new_note: Json<Note>, db: &State<DbConn>) -> Result<Json<Note>, Status> {
    let mut note = new_note.into_inner();
    let conn = db.0.lock().map_err(|_| Status::InternalServerError)?;

    // Databáze sama vygeneruje další ID (AUTOINCREMENT), vstupní note.id ignorujeme
    conn.execute(
        "INSERT INTO notes (title, author, content) VALUES (?1, ?2, ?3)",
        params![note.title, note.author, note.content], // <-- případně upravte název pole
    )
    .map_err(|_| Status::InternalServerError)?;

    // Získáme nově vygenerované ID a zapíšeme ho do struktury pro odpověď
    note.id = conn.last_insert_rowid() as usize;

    Ok(Json(note))
}

// DELETE: Nyní vyžaduje platný AdminKey, jinak vrátí 401 Unauthorized
#[delete("/notes/<id>")]
fn delete_note(id: usize, _admin: AdminKey, db: &State<DbConn>) -> Status {
    let conn = match db.0.lock() {
        Ok(c) => c,
        Err(_) => return Status::InternalServerError,
    };

    let rows_affected = match conn.execute("DELETE FROM notes WHERE id = ?1", params![id as i64]) {
        Ok(rows) => rows,
        Err(_) => return Status::InternalServerError,
    };

    if rows_affected > 0 {
        Status::Ok // 200
    } else {
        Status::NotFound // 404
    }
}

// Pomocná funkce pro sestavení aplikace (využije ji #[launch] i testy)
fn build_rocket(conn: Connection) -> Rocket<Build> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS notes (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            author TEXT NOT NULL,
            content TEXT NOT NULL
        )",
        [],
    )
    .expect("Nepodařilo se vytvořit tabulku notes");

    rocket::build()
        .manage(DbConn(Mutex::new(conn)))
        .mount("/api", routes![create_note, get_notes, delete_note])
}

#[launch]
fn rocket() -> _ {
    rocket::build();
    let conn = Connection::open("notes.db").expect("Nepodařilo se načíst databázi");
    build_rocket(conn)
}
