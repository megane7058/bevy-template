use bevy::prelude::*;
use bevy_framepace::FramepacePlugin;
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            EguiPlugin::default(),
            FramepacePlugin,
            WorldInspectorPlugin::new(),
        ))
        .run();
}
