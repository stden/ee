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
        Exercise { id: 4, word: "ma läksin".to_string(), translation: "I went (minema)".to_string(), difficulty: "Elementary".to_string() },
        Exercise { id: 5, word: "ma sõin".to_string(), translation: "I ate (sööma)".to_string(), difficulty: "Elementary".to_string() },
        Exercise { id: 6, word: "ma ostsin".to_string(), translation: "I bought (ostma)".to_string(), difficulty: "Elementary".to_string() },
        Exercise { id: 7, word: "ma nägin".to_string(), translation: "I saw (nägema)".to_string(), difficulty: "Elementary".to_string() },
        Exercise { id: 8, word: "sa rääkisid".to_string(), translation: "you spoke (rääkima)".to_string(), difficulty: "Elementary".to_string() },
        Exercise { id: 9, word: "ta luges".to_string(), translation: "he/she read (lugema)".to_string(), difficulty: "Elementary".to_string() },
        Exercise { id: 10, word: "ta tuli".to_string(), translation: "he/she came (tulema)".to_string(), difficulty: "Elementary".to_string() },
        Exercise { id: 11, word: "ta oli".to_string(), translation: "he/she was (olema)".to_string(), difficulty: "Elementary".to_string() },
        Exercise { id: 12, word: "me tegime".to_string(), translation: "we did (tegema)".to_string(), difficulty: "Elementary".to_string() },
        Exercise { id: 13, word: "me jõime".to_string(), translation: "we drank (jooma)".to_string(), difficulty: "Elementary".to_string() },
        Exercise { id: 14, word: "me olime".to_string(), translation: "we were (olema)".to_string(), difficulty: "Elementary".to_string() },
        Exercise { id: 15, word: "nad elasid".to_string(), translation: "they lived (elama)".to_string(), difficulty: "Elementary".to_string() },
        Exercise { id: 16, word: "minu".to_string(), translation: "my".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 17, word: "nimi".to_string(), translation: "name".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 18, word: "ja".to_string(), translation: "and".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 19, word: "ma".to_string(), translation: "I".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 20, word: "elan".to_string(), translation: "I live (elama)".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 21, word: "räägin".to_string(), translation: "I talk (rääkima)".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 22, word: "teile".to_string(), translation: "to you (polite or plural)".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 23, word: "oma".to_string(), translation: "own".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 24, word: "perest".to_string(), translation: "about family (pere)".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 25, word: "mul on".to_string(), translation: "I have".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 26, word: "on".to_string(), translation: "is".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 27, word: "ema".to_string(), translation: "mother".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 28, word: "isa".to_string(), translation: "father".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 29, word: "üks".to_string(), translation: "one".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 30, word: "õde".to_string(), translation: "sister".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 31, word: "töötab".to_string(), translation: "works (töötama)".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 32, word: "gümnaasiumis".to_string(), translation: "at the gymnasium (high school)".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 33, word: "inglise".to_string(), translation: "English".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 34, word: "keele".to_string(), translation: "language (keel, genitive)".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 35, word: "õpetaja".to_string(), translation: "teacher".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 36, word: "tema".to_string(), translation: "his / her".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 37, word: "lossis".to_string(), translation: "in the castle (loss)".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 38, word: "seal".to_string(), translation: "there".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 39, word: "asub".to_string(), translation: "is located (asuma)".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 40, word: "muuseum".to_string(), translation: "museum".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 41, word: "mu".to_string(), translation: "my (informal)".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 42, word: "töötanud".to_string(), translation: "worked (töötama)".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 43, word: "juba".to_string(), translation: "already".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 44, word: "aastat".to_string(), translation: "years (aasta)".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 45, word: "nii et".to_string(), translation: "so".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 46, word: "ta".to_string(), translation: "he / she".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 47, word: "ise".to_string(), translation: "himself / herself".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 48, word: "ka".to_string(), translation: "also".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 49, word: "nagu".to_string(), translation: "like".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 50, word: "muuseumieksponaat".to_string(), translation: "museum exhibit".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 51, word: "õe".to_string(), translation: "sister's (õde)".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 52, word: "õppinud".to_string(), translation: "studied (õppima)".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 53, word: "psühholoogiat".to_string(), translation: "psychology".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 54, word: "aga".to_string(), translation: "but".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 55, word: "praegu".to_string(), translation: "now".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 56, word: "joogaõpetaja".to_string(), translation: "yoga teacher".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 57, word: "olen".to_string(), translation: "I am (olema)".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 58, word: "abielus".to_string(), translation: "married".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 59, word: "kes".to_string(), translation: "who".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 60, word: "on pärit".to_string(), translation: "is from".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 61, word: "meil on".to_string(), translation: "we have".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 62, word: "väike".to_string(), translation: "small".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 63, word: "armas".to_string(), translation: "dear / lovely".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 64, word: "tütar".to_string(), translation: "daughter".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 65, word: "ei ole".to_string(), translation: "is not".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 66, word: "autot".to_string(), translation: "car (auto)".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 67, word: "muidugi".to_string(), translation: "of course".to_string(), difficulty: "Beginner".to_string() },
        Exercise { id: 68, word: "jalgrattad".to_string(), translation: "bicycles (jalgratas)".to_string(), difficulty: "Beginner".to_string() },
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
