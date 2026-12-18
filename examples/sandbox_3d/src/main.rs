use runvy_engine::app::{RunvyApp, RunvyWindowConfig};
use runvy_engine::core::components::{DirectionalLight, Mesh, MeshRenderer, PointLight, Transform};
use runvy_engine::core::glam::{Quat, Vec3};
use runvy_engine::core::resources::Time;
use runvy_engine::ecs::{QueryMut, Res, World, R, W};
use runvy_engine::system;

use crate::camera_ctrl::spawn_camera;

mod camera_ctrl;

#[system(Update)]
fn rotate_cubes(time: Res<Time>, q: QueryMut<(W<Transform>, R<MeshRenderer>)>) {
    let dt = time.delta;
    for (_, (transform, _mesh)) in q {
        transform.rotation *= Quat::from_rotation_y(0.5 * dt);
    }
}

fn main() {
    let mut world = World::new();

    world.spawn((Transform::default(), DirectionalLight::default()));
    world.spawn((Transform::default(), PointLight::default()));

    world.spawn((
        Transform {
            position: Vec3::new(-1.5, 0.0, 0.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        MeshRenderer::new(Mesh::cube(1.0)),
    ));

    world.spawn((
        Transform {
            position: Vec3::new(1.5, 0.0, 0.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::new(2.0, 2.0, 2.0),
        },
        MeshRenderer::new(Mesh::cube(1.0)),
    ));

    let _ = spawn_camera(&mut world);

    let config = RunvyWindowConfig {
        title: "Runvy 3D Sandbox - rotating cubes".to_string(),
        width: 1280,
        height: 720,
        fullscreen: false,
        vsync: false,
        show_fps_in_title: true,
        window_icon: None,
        luau_types_path: None,
    };

    let _ = RunvyApp::run_with_config(world, config);
}
