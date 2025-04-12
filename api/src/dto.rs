use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserDto {
    user_name: String,
    room_id: Option<String>,
}

impl UserDto {
    pub fn new(user_name: String, room_id: Option<String>) -> Self {
        UserDto { user_name, room_id }
    }

    pub fn from_option(user_name: Option<String>, room_id: Option<String>) -> Self {
        UserDto { user_name: user_name.expect("User name is empty"), room_id }
    }

    pub fn get_name(&self) -> &String {
        &self.user_name
    }
}
