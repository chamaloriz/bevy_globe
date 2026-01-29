use bevy::{
    pbr::decal::{ForwardDecal, ForwardDecalMaterial, ForwardDecalMaterialExt},
    prelude::*,
};
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};

pub struct SateliteProjectionPlugin;

impl Plugin for SateliteProjectionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_satelite)
            .add_systems(EguiPrimaryContextPass, ui_system);
    }
}

fn spawn_satelite(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut decal_standard_materials: ResMut<Assets<ForwardDecalMaterial<StandardMaterial>>>,
) {
    commands.spawn((
        Name::new("Decal"),
        ForwardDecal,
        MeshMaterial3d(decal_standard_materials.add(ForwardDecalMaterial {
            base: StandardMaterial {
                base_color_texture: Some(
                    asset_server.load("global_surface_and_cloud_top_temperatures.png"),
                ),
                alpha_mode: AlphaMode::Blend,
                ..default()
            },
            extension: ForwardDecalMaterialExt {
                depth_fade_factor: 2.0,
            },
        })),
        Transform::from_xyz(0.0, 0.0, 0.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn ui_system(mut commands: Commands, mut contexts: EguiContexts) -> Result {
    egui::Window::new("Satelite").show(contexts.ctx_mut()?, |ui| {});
    Ok(())
}
