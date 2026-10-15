use actix_web::{get, web, App, HttpResponse, HttpServer, Responder};
use serde::Serialize;

#[derive(Serialize)]
struct Exercise {
    id: u32,
    word: String,
    translation: String,
    difficulty: String,
}

#[get("/health")]
async fn health_check() -> impl Responder {
    HttpResponse::Ok().body("Backend is healthy!")
}

#[get("/exercises")]
async fn get_exercises() -> impl Responder {
    let exercises = vec![
        Exercise { id: 1, word: "Tere".to_string(), translation: "Hello".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 2, word: "Aitäh".to_string(), translation: "Thank you".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 3, word: "Palun".to_string(), translation: "Please".to_string(), difficulty: "Beginner".to_string() },
    ];
    HttpResponse::Ok().json(exercises)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .service(health_check)
            .service(get_exercises)
    })
    .bind(("127.0.0.1", 8000))?
    .run()
    .await
}
