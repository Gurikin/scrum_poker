use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RoomDto {
    pub room_id: Uuid,
    participants: Vec<UserDto>,
    grade: EstimateGrade,
    estimates: EstimatesDto,
}

impl RoomDto {
    pub fn new(room_id: Uuid, participants: Vec<UserDto>) -> Self {
        let estimates = EstimatesDto {
            estimates: HashMap::new(),
            is_shown: false,
        };
        RoomDto {
            room_id,
            participants,
            grade: EstimateGrade::default(),
            estimates,
        }
    }

    pub fn set_estimate(&mut self, estimate: &UserEstimateDto) {
        self.estimates
            .estimates
            .insert(estimate.user_name.clone(), estimate.estimate);
    }

    pub fn toggle_is_shown(&mut self, is_shown: bool) {
        self.estimates.is_shown = is_shown;
    }

    pub fn add_participant(&mut self, user: &UserDto) {
        self.participants.push(user.clone());
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserDto {
    #[serde(alias = "userName")]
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
    pub estimates: HashMap<String, f32>,
    pub is_shown: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserEstimateDto {
    user_name: String,
    estimate: f32,
}
