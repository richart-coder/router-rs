use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
#[derive(PartialEq, Debug)]
#[allow(dead_code)]
pub enum RequestMethod {
    GET,
    POST,
    PUT,
    DELETE,
}

#[allow(dead_code)]
pub struct Request {
    pub url: &'static str,
    pub method: RequestMethod,

    pub headers: HashMap<&'static str, &'static str>,
    pub body: String,
}

#[allow(dead_code)]
pub struct Response {
    pub status: u16,
    pub headers: HashMap<&'static str, &'static str>,
    pub body: String,
}

struct RouteEntry {
    method: RequestMethod,
    path: &'static str,
    handler: Box<dyn Fn(&Request) -> Response + Send + Sync>,
}

struct Router {
    routes: Vec<RouteEntry>,
}

impl Router {
    fn new() -> Self {
        Router { routes: vec![] }
    }
}

static ROUTER: OnceLock<Mutex<Router>> = OnceLock::new();

fn get_router() -> &'static Mutex<Router> {
    ROUTER.get_or_init(|| Mutex::new(Router::new()))
}

pub fn add_route(
    method: RequestMethod,
    path: &'static str,
    handler: Box<dyn Fn(&Request) -> Response + Send + Sync>,
) {
    let mut router = get_router().lock().unwrap();

    router.routes.push(RouteEntry {
        method,
        path,
        handler,
    });
}

pub fn route(request: &Request) -> Response {
    let router = get_router().lock().unwrap();

    for route_entry in &router.routes {
        if route_entry.method == request.method && route_entry.path == request.url {
            return (route_entry.handler)(request);
        }
    }

    Response {
        status: 404,
        headers: HashMap::new(),
        body: String::from("Not Found"),
    }
}
