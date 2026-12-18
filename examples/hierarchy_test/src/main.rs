use runvy_engine::{
    app::{RunvyApp, RunvyWindowConfig},
    asset::load_image,
    core::{
        components::{Camera, SpriteRenderer, Transform},
        Vec3,
    },
    ecs::World,
    load_script,
};

fn main() {
    let mut world = World::new();

    spawn_hierarchy_entity(&mut world);

    let _ = world.spawn((Transform::default(), Camera::new_orthographic(320., 180.)));

    let config = RunvyWindowConfig {
        title: "Hierarchy Test".to_string(),
        width: 1280,
        height: 720,
        vsync: false,
        show_fps_in_title: true,
        luau_types_path: None,
        ..Default::default()
    };

    let _ = RunvyApp::run_with_config(world, config);
}

fn spawn_hierarchy_entity(world: &mut World) {
    let texture = load_image!("assets/art/Tester1.png");
    let texture2 = load_image!("assets/art/Tester2.png");

    let p = world.spawn((
        Transform::default(),
        SpriteRenderer::new(Some(texture)),
        load_script!("scripts/move.luau"),
    ));
    let c = world.spawn((
        Transform {
            position: Vec3::new(10., 10., 10.),
            ..Default::default()
        },
        SpriteRenderer::new(Some(texture2)),
        load_script!("scripts/move2.luau"),
    ));

    let _ = world.add_child(p, c);
}
