use bevy_ecs::prelude::Component;

#[derive(Component, Default)]
pub struct VisibilityComponent {
    pub visible: bool,
}

impl VisibilityComponent {

    pub fn visible() -> VisibilityComponent {
        VisibilityComponent { visible: true }
    }

    pub fn hidden() -> VisibilityComponent {
        VisibilityComponent { visible: false }
    }

}