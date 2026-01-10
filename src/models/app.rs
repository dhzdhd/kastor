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
    pub method: HttpMethod,
    pub params: HttpParam,
    pub headers: HttpHeader,
    pub auth: HttpAuth,
    pub body: HttpBody,
}

enum HttpAuth {
    NoAuth,
    Basic(String, String),
    ApiKey(String, String),
    OAuth2(String, String, String),
}

struct FolderData {
    pub id: String,
    pub name: String,
    pub description: String,
    pub headers: HttpHeader,
    pub variables: Vec<Variable>,
}

pub enum RequestType {
    Http(HttpData),
    Folder(FolderData),
}

pub struct Request {
    pub parent: Option<String>,
    pub name: String,
    pub description: String,
    pub url: String,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    pub req_type: RequestType,
}
