use bevy::prelude::*;
#[allow(unused_imports, clippy::single_component_path_imports)]
#[cfg(not(target_family = "wasm"))]
#[cfg(debug_assertions)]
use bevy_dylib;

mod ask;
mod avatar;
mod bsky;
mod compat;
use compat::*;
mod camera;
mod config;
mod connect;
mod github;

fn main() -> AppExit {
    bevy::app::App::new()
        .add_plugins((
            avatar::Stuff,
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "skyweb".into(),
                        canvas: Some("#bevy".into()),
                        fit_canvas_to_parent: true,
                        ime_enabled: true,
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin {
                    file_path: "./".into(),
                    meta_check: bevy::asset::AssetMetaCheck::Never,
                    ..default()
                }),
            MeshPickingPlugin,
            bevy_egui::EguiPlugin::default(),
            ask::Stuff,
            bsky::Stuff,
            connect::Stuff,
            config::Stuff,
            camera::Stuff,
        ))
        .init_state::<Game>()
        .add_systems(
            Startup,
            (compat::alive, |mut commands: Commands| {
                commands.spawn((
                    Camera2d,
                    Projection::Orthographic(OrthographicProjection {
                        scale: 0.5,
                        ..OrthographicProjection::default_2d()
                    }),
                ));
            }),
        )
        .run()
}

static BSKY: std::sync::LazyLock<
    atrium_api::client::AtpServiceClient<atrium_xrpc_client::reqwest::ReqwestClient>,
> = std::sync::LazyLock::new(|| {
    atrium_api::client::AtpServiceClient::new(atrium_xrpc_client::reqwest::ReqwestClient::new(
        "https://public.api.bsky.app",
    ))
});

static GITHUB: std::sync::LazyLock<octocrab::Octocrab> =
    std::sync::LazyLock::new(|| octocrab::Octocrab::builder().build().unwrap());

#[derive(Default, PartialEq)]
enum Platform {
    #[default]
    BSky,
    Github,
}

impl AsRef<str> for Platform {
    fn as_ref(&self) -> &str {
        match self {
            Platform::BSky => "bsky",
            Platform::Github => "github",
        }
    }
}

#[derive(Resource, Reflect)]
struct Config {
    paused: bool,
    speed: usize,
    charge: f64,
    link: f64,
    size: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            paused: false,
            speed: 1,
            charge: -30.0,
            link: 30.0,
            size: 6.0,
        }
    }
}

#[derive(Event)]
struct Rebuild;

#[derive(Resource, Deref)]
struct Orb(Handle<Mesh>);

#[derive(Resource, Deref)]
struct Lines(Handle<Mesh>);

#[derive(Resource, Deref, DerefMut)]
struct Sim {
    #[deref]
    sim: fjadra::Simulation,
    nodes: Vec<fjadra::Node>,
    links: Vec<(usize, usize)>,
}

#[derive(Component)]
struct User {
    handle: String,
    shared: Vec<Entity>,
    index: usize,
}

#[derive(Resource, Deref, DerefMut, Default)]
struct Network {
    #[deref]
    map: std::collections::BTreeMap<String, Entity>,
    max: usize,
}

#[derive(States, Default, Debug, Eq, PartialEq, Hash, Clone)]
enum Game {
    #[default]
    Ask,
    Get(Platform),
    Connect,
}
