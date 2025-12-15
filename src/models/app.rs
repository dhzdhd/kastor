pub struct Variable<'a> {
    key: &'a str,
    value: &'a str,
    secret: bool,
}

pub struct Environment<'a> {
    name: &'a str,
    variables: Vec<Variable<'a>>,
}

pub enum Request {
    Http,
    Grpc,
    GraphQL,
    WebSocket,
    Folder(Box<Request>),
}
