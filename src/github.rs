use super::*;

pub struct Stuff;

impl Plugin for Stuff {
    fn build(&self, app: &mut App) {}
}

#[derive(Resource, Deref)]
pub struct Profile(pub octocrab::models::UserProfile);
