use prost::Message;

#[derive(Message)]
pub(super) struct RegisterRequest {
    #[prost(string, optional, tag = "1")]
    pub account: Option<String>,
    #[prost(string, optional, tag = "2")]
    pub password: Option<String>,
    #[prost(string, optional, tag = "3")]
    pub mail_box: Option<String>,
}

#[derive(Message)]
pub(super) struct RegisterResponse {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

#[derive(Clone, Message)]
pub(super) struct Server {
    #[prost(uint32, repeated, packed = "false", tag = "1")]
    pub ids: Vec<u32>,
    #[prost(string, required, tag = "2")]
    pub ip: String,
    #[prost(uint32, required, tag = "3")]
    pub port: u32,
    #[prost(uint32, required, tag = "4")]
    pub state: u32,
    #[prost(string, required, tag = "5")]
    pub name: String,
    #[prost(uint32, optional, tag = "6")]
    pub tag_state: Option<u32>,
    #[prost(uint32, optional, tag = "7")]
    pub sort: Option<u32>,
    #[prost(string, optional, tag = "8")]
    pub proxy_ip: Option<String>,
    #[prost(uint32, optional, tag = "9")]
    pub proxy_port: Option<u32>,
}

#[derive(Message)]
pub(super) struct ListRequest {
    #[prost(uint32, optional, tag = "1")]
    pub arg: Option<u32>,
}

#[derive(Message)]
pub(super) struct ListResponse {
    #[prost(message, repeated, tag = "1")]
    pub servers: Vec<Server>,
}

#[derive(Message)]
pub(super) struct LoginRequest {
    #[prost(uint32, optional, tag = "1")]
    pub login_type: Option<u32>,
    #[prost(string, optional, tag = "2")]
    pub arg1: Option<String>,
    #[prost(string, optional, tag = "3")]
    pub arg2: Option<String>,
    #[prost(string, optional, tag = "4")]
    pub arg3: Option<String>,
    #[prost(string, optional, tag = "5")]
    pub arg4: Option<String>,
    #[prost(string, optional, tag = "6")]
    pub check_key: Option<String>,
    #[prost(uint32, optional, tag = "7")]
    pub device: Option<u32>,
}

#[derive(Message)]
pub(super) struct LoginResponse {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub servers: Vec<Server>,
    #[prost(uint32, required, tag = "3")]
    pub account_id: u32,
    #[prost(string, required, tag = "4")]
    pub ticket: String,
    #[prost(uint32, optional, tag = "6")]
    pub device: Option<u32>,
}

#[derive(Message)]
pub(super) struct JoinRequest {
    #[prost(uint32, optional, tag = "1")]
    pub account_id: Option<u32>,
    #[prost(string, optional, tag = "2")]
    pub ticket: Option<String>,
    #[prost(string, optional, tag = "3")]
    pub platform: Option<String>,
    #[prost(uint32, optional, tag = "4")]
    pub server_id: Option<u32>,
    #[prost(string, optional, tag = "5")]
    pub check_key: Option<String>,
    #[prost(string, optional, tag = "6")]
    pub device_id: Option<String>,
}

#[derive(Message)]
pub(super) struct JoinResponse {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub user_id: u32,
    #[prost(string, required, tag = "3")]
    pub ticket: String,
}
