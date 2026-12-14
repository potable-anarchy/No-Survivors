use super::*;
use crate::level::{Layers, Object};
use glam::vec2;

const LEFT: Vec2 = Vec2::new(-16., 0.);
const RIGHT: Vec2 = Vec2::new(16., 0.);
const ORIGIN: IVec2 = IVec2::ZERO;

fn object(kind: &str, pos: Vec2) -> Object {
    Object {
        kind: kind.into(),
        pos,
        text: String::new(),
        rotation: 0.,
    }
}

// A 3×3 floor with a single obstacle in the middle.
fn room(kind: &str) -> Map {
    let mut layers = Layers::default();
    for y in -1..=1 {
        for x in -1..=1 {
            layers
                .floors
                .push(object("Tile_Floor_Wood", center(ivec2(x, y))));
        }
    }
    layers.player.push(object("Tile_Player_Start", LEFT));
    let obstacle = object(kind, Vec2::ZERO);
    if matches!(kind, "Tile_Bookshelf" | "Tile_Chair") {
        layers.furniture.push(obstacle);
        layers.items.push(object("Tile_Item_Key", Vec2::ZERO));
    } else {
        layers.walls.push(obstacle);
    }
    Map::new(&Level {
        name: "room".into(),
        layers,
    })
}

#[test]
fn original_map_tiles_have_art_and_all_spawns_and_teleporters_are_clear() {
    for entry in std::fs::read_dir("levels").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "arr") {
            continue;
        }
        let bytes = std::fs::read(&path).unwrap();
        let level = Level::from_arr(path.to_str().unwrap(), &bytes).unwrap();
        let map = Map::new(&level);
        let l = &level.layers;
        for o in l
            .floors
            .iter()
            .chain(&l.walls)
            .chain(&l.furniture)
            .chain(&l.items)
        {
            assert_ne!(art::tile(&o.kind), 0, "{path:?}: {o:?}");
        }
        for o in l.player.iter().chain(&l.enemies).chain(&l.teleporters) {
            assert!(map.walkable(o.pos), "{path:?}: {o:?}");
        }
    }
}

#[test]
fn actor_radii_slide_along_obstacles_and_stop_at_missing_floor() {
    let mut map = room("Tile_Wall");
    let mut p = LEFT;
    for _ in 0..5 {
        p = map.step_player(p, vec2(1., 1.), &mut 0);
    }
    assert_eq!(p, vec2(-14.5, 5.));
    let mut g = LEFT;
    for _ in 0..5 {
        g = map.step_guard(g, vec2(1., 1.));
    }
    assert_eq!(g, vec2(-12.5, 5.));
    assert_eq!(
        map.step_player(LEFT, vec2(-2., 0.), &mut 0),
        vec2(-17.5, 0.)
    );
    assert!(!map.walkable(LEFT * 2.));
}

#[test]
fn axial_and_corner_sight_is_symmetric() {
    let map = room("Tile_Wall");
    let top = vec2(0., -16.);
    for (a, b, clear) in [
        (LEFT, RIGHT, false),
        (top, -top, false),
        (LEFT, -top, false), // touches exactly one corner
        (LEFT, vec2(0., 15.9), false),
        (LEFT, vec2(0., 16.1), true),
        (LEFT + top, RIGHT + top, true),
        (LEFT, LEFT, true),
    ] {
        assert_eq!(map.visible(a, b), clear, "{a} -> {b}");
        assert_eq!(map.visible(b, a), clear, "{b} -> {a}");
    }
}

#[test]
fn only_players_open_doors_and_occupied_doors_stay_open() {
    let mut map = room("Tile_Door1");
    let mut pos = LEFT;
    for _ in 0..10 {
        pos = map.step_guard(pos, Vec2::X * 2.);
    }
    assert_eq!(pos.x, -12.5);
    assert!(!map.walkable(Vec2::ZERO));
    assert!(!map.visible(LEFT, RIGHT));
    map.step_player(LEFT, Vec2::X * 2., &mut 0);
    assert!(map.visible(LEFT, RIGHT));
    assert_eq!(map.sounds, Sound::Open.bit());
    let mut guards = [Guard::new(Vec2::ZERO, 0.)];
    for _ in 0..150 {
        map.close_doors(Vec2::ZERO, &[]);
        map.close_doors(RIGHT, &guards);
    }
    assert!(map.walkable(Vec2::ZERO));
    guards[0].alive = false;
    for _ in 0..125 {
        map.close_doors(RIGHT, &guards);
    }
    assert!(!map.walkable(Vec2::ZERO));
    assert_ne!(map.sounds & Sound::Close.bit(), 0);
}

#[test]
fn unlocking_costs_one_key_even_if_the_door_closes_again() {
    let mut map = room("Tile_Door Locked");
    let step = Vec2::X * 2.;
    map.step_player(LEFT, step, &mut 0);
    assert!(map.locked);
    assert!(!map.walkable(Vec2::ZERO));
    let mut keys = 2;
    for _ in 0..2 {
        map.step_player(LEFT, step, &mut keys);
        assert!(!map.locked);
        assert_eq!(keys, 1);
        assert!(map.walkable(Vec2::ZERO));
        for _ in 0..125 {
            map.close_doors(RIGHT, &[]);
        }
        assert!(!map.walkable(Vec2::ZERO));
    }
}

#[test]
fn breaking_a_window_changes_its_frame_and_sound_only_once() {
    let mut map = room("Tile_Window");
    let mut rng = Rng::default();
    let intact = map.cell(ORIGIN).unwrap().frame();
    assert!(map.visible(LEFT, RIGHT));
    assert!(!map.hit(ORIGIN, Weapon::Enemy, 1, &mut rng));
    assert_ne!(map.cell(ORIGIN).unwrap().frame(), intact);
    assert_eq!(map.sounds, Sound::Glass.bit());
    map.sounds = 0;
    assert!(!map.hit(ORIGIN, Weapon::Pistol, 2, &mut rng));
    assert_eq!(map.sounds, 0);
    assert!(map.visible(LEFT, RIGHT));
    assert!(!map.walkable(Vec2::ZERO));
}

#[test]
fn fragile_walls_take_two_hits_and_ordinary_doors_can_break() {
    let mut rng = Rng::default();
    let mut wall = room("Tile_Destructible Wall");
    for hit in 1..=2 {
        assert!(wall.hit(ORIGIN, Weapon::Rifle, hit, &mut rng));
        assert_eq!(wall.walkable(Vec2::ZERO), hit == 2);
        assert_eq!(wall.visible(LEFT, RIGHT), hit == 2);
    }
    for kind in ["Tile_Door1", "Tile_Door Locked", "Tile_Door Elevator"] {
        let mut map = room(kind);
        assert_eq!(
            map.hit(ORIGIN, Weapon::Rifle, 1, &mut rng),
            kind != "Tile_Door1"
        );
        assert!(!map.walkable(Vec2::ZERO));
        assert!(map.hit(ORIGIN, Weapon::Shotgun, 2, &mut rng));
        assert_eq!(map.walkable(Vec2::ZERO), kind == "Tile_Door1");
    }
}

#[test]
fn hidden_loot_requires_removing_cover_and_is_collected_only_once() {
    let mut rng = Rng::default();
    for kind in ["Tile_Bookshelf", "Tile_Chair"] {
        let mut map = room(kind);
        assert_eq!(map.visible(LEFT, RIGHT), kind == "Tile_Chair");
        assert!(map.collect(Vec2::ZERO).is_empty());
        map.aim(Vec2::ZERO, 1);
        assert!(!map.hit(ORIGIN, Weapon::Pistol, 27, &mut rng));
        assert!(!map.walkable(Vec2::ZERO));
        map.aim(Vec2::ZERO, 30);
        assert!(map.hit(ORIGIN, Weapon::Pistol, 55, &mut rng));
        assert!(map.visible(LEFT, RIGHT));
        assert_eq!(map.collect(Vec2::ZERO), [art::tile("Tile_Item_Key")]);
        assert!(map.collect(Vec2::ZERO).is_empty());
    }
}
