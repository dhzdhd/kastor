use chrono::NaiveDateTime;

pub struct Variable {
    key: String,
    value: String,
    secret: bool,
    active: bool,
}

pub struct Environment {
    name: String,
    variables: Vec<Variable>,
}

enum HttpMethod {
    GET,
    PUT,
    POST,
    PATCH,
    DELETE,
    OPTIONS,
    QUERY,
    HEAD,
    CUSTOM(String),
}

enum HttpParam {
    Inherit,
    Params(Vec<Variable>),
}

enum HttpBody {
    None,
    Binary(Vec<u8>),
    Other(String),
    Json(String),
    Xml(String),
    UrlEncoded(Vec<Variable>),
    MultiPart(Vec<Variable>),
}

enum HttpHeader {
    Inherit,
    Headers(Vec<Variable>),
}

struct HttpData {
    method: HttpMethod,
    params: HttpParam,
    headers: HttpHeader,
    auth: HttpAuth,
    body: HttpBody,
}

enum HttpAuth {}

struct FolderData {
    id: String,
    name: String,
    description: String,
    headers: HttpHeader,
    variables: Vec<Variable>,
}

pub enum RequestType {
    Http(HttpData),
    Folder(FolderData),
}

pub struct Request {
    parent: Option<String>,
    name: String,
    description: String,
    url: String,
    created_at: NaiveDateTime,
    updated_at: NaiveDateTime,
    req_type: RequestType,
}
