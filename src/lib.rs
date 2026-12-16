use std::collections::HashMap;

use crate::custom_types::body::{Body, infer_value};

mod custom_types {
    pub mod body;
}
pub struct App {
    pub current_key_input: String,
    pub current_value_input: String,
    pub current_json_body: HashMap<String, Body>,
    pub current_json_response: HashMap<String, Body>,
    pub current_screen: CurrentScreen,
    pub currently_editing_body: Option<CurrentlyEditingBody>,
}

impl App {
    pub fn save_key_pairs(&mut self) {
        self.current_json_body.insert(
            self.current_key_input.clone(),
            infer_value(self.current_value_input.clone()),
        );
        self.current_key_input = String::new();
        self.current_value_input = String::new();
        self.currently_editing_body = None;
    }

    pub fn new() -> App {
        App {
            current_key_input: String::new(),
            current_value_input: String::new(),
            current_json_body: HashMap::new(),
            current_json_response: HashMap::new(),
            current_screen: CurrentScreen::Main,
            currently_editing_body: None,
        }
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

pub enum CurrentScreen {
    Main,
    Editing,
    Exiting,
}

pub enum CurrentlyEditingBody {
    Key,
    Value,
}

pub enum BodyTypes {
    Raw,
    File,
    FormURLEncoded,
    Multipart,
    GraphQL,
    Stream,
}
