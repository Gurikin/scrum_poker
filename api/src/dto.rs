use std::collections::HashMap;

use axum_session_sqlx::SessionPgSession;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::consts::{ESTIMATES_FIELD_NAME_CONST, PARTICIPANTS_FIELD_NAME_CONST, ROOM_ID_CONST};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RoomDto {
    pub room_id: Uuid,
    participants: Vec<UserDto>,
    grade: EstimateGrade,
    estimates: Option<EstimatesDto>,
}

impl RoomDto {
    pub fn from_session_data(session: &SessionPgSession) -> Self {
        RoomDto {
            room_id: session
                .get(ROOM_ID_CONST)
                .unwrap_or(Uuid::new_v4()),
            participants: session
                .get(PARTICIPANTS_FIELD_NAME_CONST)
                .expect("Expect at least one participant in session"),
            grade: EstimateGrade::default(),
            estimates: session.get(ESTIMATES_FIELD_NAME_CONST),
        }
    }

    pub fn new(room_id: Uuid, participants: Vec<UserDto>) -> Self {
        RoomDto {
            room_id,
            participants,
            grade: EstimateGrade::default(),
            estimates: None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserDto {
    user_name: String,
}

impl UserDto {
    pub fn new(user_name: String) -> Self {
        UserDto { user_name }
    }

    pub fn from_option(user_name: Option<String>) -> Self {
        UserDto {
            user_name: user_name.expect("User name is empty"),
        }
    }

    pub fn get_name(&self) -> &String {
        &self.user_name
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EstimateGrade {
    grade: Vec<f32>,
}

impl Default for EstimateGrade {
    fn default() -> Self {
        Self {
            grade: vec![
                0.0, 0.5, 1.0, 2.0, 3.0, 4.0, 5.0, 8.0, 10.0, 15.0, 25.0, 50.0,
            ],
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EstimatesDto {
    estimates: HashMap<String, f32>,
    is_shown: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserEstimateDto {
    estimate: f32,
}
