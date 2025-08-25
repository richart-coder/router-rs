mod router;

use router::{Request, RequestMethod, Response};
use router_macros::{delete, get, post, put};
use std::collections::HashMap;

#[get("/hello")]
fn hello_handler(_req: &Request) -> Response {
    Response {
        status: 200,
        headers: HashMap::new(),
        body: String::from("Hello, world!"),
    }
}

#[post("/users")]
fn create_user(_req: &Request) -> Response {
    Response {
        status: 201,
        headers: HashMap::new(),
        body: String::from("User created"),
    }
}

#[put("/users/123")]
fn update_user(_req: &Request) -> Response {
    Response {
        status: 200,
        headers: HashMap::new(),
        body: String::from("User updated"),
    }
}

#[delete("/users/123")]
fn delete_user(_req: &Request) -> Response {
    Response {
        status: 204,
        headers: HashMap::new(),
        body: String::from(""),
    }
}

fn main() {
    let get_request = Request {
        url: "/hello",
        method: RequestMethod::GET,
        headers: HashMap::new(),
        body: String::from(""),
    };

    let response = router::route(&get_request);

    if response.status >= 200 && response.status <= 299 {
        println!(
            "GET /hello - Status: {}, Body: {}",
            response.status, response.body
        );
    }

    let post_request = Request {
        url: "/users",
        method: RequestMethod::POST,
        headers: HashMap::new(),
        body: String::from(r#"{"name": "John"}"#),
    };

    let response = router::route(&post_request);
    if response.status >= 200 && response.status <= 299 {
        println!(
            "POST /users - Status: {}, Body: {}",
            response.status, response.body
        );
    }

    let put_request = Request {
        url: "/users/123",
        method: RequestMethod::PUT,
        headers: HashMap::new(),
        body: String::from(r#"{"name": "Jane"}"#),
    };

    let response = router::route(&put_request);
    if response.status >= 200 && response.status <= 299 {
        println!(
            "PUT /users/123 - Status: {}, Body: {}",
            response.status, response.body
        );
    }

    let delete_request = Request {
        url: "/users/123",
        method: RequestMethod::DELETE,
        headers: HashMap::new(),
        body: String::from(""),
    };

    let response = router::route(&delete_request);
    if response.status >= 200 && response.status <= 299 {
        println!(
            "DELETE /users/123 - Status: {}, Body: {}",
            response.status, response.body
        );
    }
}
