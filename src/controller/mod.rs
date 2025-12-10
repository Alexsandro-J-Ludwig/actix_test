use actix_web::{HttpResponse};
use local_ip_address::local_ip;
use serde_json::json;

pub mod controller {
    use actix_web::get;
    use crate::controller::HttpResponse;
    use crate::controller::json;
    use crate::controller::local_ip;
    use crate::Responder;

#[get("/")]
    pub async fn index() -> impl Responder {
        let ip = local_ip().unwrap();
        let json = json!({
           "IP": ip.to_string()
        });

        let response = serde_json::to_string(&json).unwrap();
        HttpResponse::Ok().content_type("text/json").body(response)
    }

    pub async fn manual_hello() -> impl Responder {
        HttpResponse::Ok().body("Hey there!")
    }
}