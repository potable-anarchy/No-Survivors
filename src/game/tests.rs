use super::*;
use crate::level::{Layers, Object};

fn tile(kind: &str, x: i32, text: &str) -> Object {
    Object {
        pos: Vec2::X * x as f32,
        kind: kind.into(),
        rotation: 0.,
        text: text.into(),
    }
}

fn corridor() -> Level {
    Level {
        name: "test".into(),
        layers: Layers {
            floors: (0..=12)
                .map(|i| tile("Tile_Floor_Wood", 16 * i, ""))
                .collect(),
            player: vec![tile("Tile_Player_Start", 0, "")],
            ..Layers::default()
        },
    }
}

fn idle(game: &mut Game, level: &Level, frames: u32) {
    for _ in 0..frames {
        game.step(level, Vec2::ZERO, Vec2::X, false);
    }
}

#[test]
fn fusion_delays_first_fire_and_preserves_partial_recharge() {
    let level = corridor();
    let mut game = Game::new(&level);
    for _ in 0..25 {
        game.step(&level, Vec2::ZERO, Vec2::X, true);
    }
    assert_eq!(game.gun.ammo, 5);
    game.step(&level, Vec2::ZERO, Vec2::X, true);
    assert_eq!(game.gun.ammo, 4);
    idle(&mut game, &level, 29);
    game.step(&level, Vec2::ZERO, Vec2::X, true);
    assert_eq!(game.gun.ammo, 3);
    idle(&mut game, &level, 1);
    assert_eq!(game.gun.ammo, 4);
}

#[test]
fn pickups_set_capacity_and_burst_size_and_only_release_refills() {
    for (kind, weapon, capacity, pellets, interval, recharge) in [
        ("", Weapon::Pistol, 5, 1, 23, 30),
        ("Tile_Item_Pistol", Weapon::Silenced, 5, 1, 23, 45),
        ("Tile_Item_Auto Pistol", Weapon::Auto, 11, 1, 8, 15),
        ("Tile_Item_Shotgun", Weapon::Shotgun, 2, 7, 27, 45),
        ("Tile_Item_Rifle", Weapon::Rifle, 6, 1, 26, 45),
    ] {
        let mut level = corridor();
        if !kind.is_empty() {
            level.layers.items.push(tile(kind, 0, ""));
        }
        let mut game = Game::new(&level);
        idle(&mut game, &level, 30);
        assert_eq!((game.gun.weapon, game.gun.ammo), (weapon, capacity));
        for frame in 0..(capacity + 2) * interval {
            game.step(&level, Vec2::ZERO, Vec2::X, true);
            let fired = game.sounds & weapon.profile().sound.bit() != 0;
            assert_eq!(fired, frame % interval == 0 && frame < capacity * interval);
            if frame == 0 {
                assert_eq!(game.shots.len(), pellets);
            }
        }
        idle(&mut game, &level, recharge - 1);
        assert_eq!(game.gun.ammo, 0);
        idle(&mut game, &level, 1);
        assert_eq!(game.gun.ammo, 1);
        assert_ne!(game.sounds & Sound::Reload.bit(), 0);
    }
}

#[test]
fn paired_pads_rearm_after_leaving_and_process_arrival_triggers_once() {
    let mut level = corridor();
    level.layers.teleporters = vec![
        tile("Tile_Teleporter", 0, "A"),
        tile("Tile_Teleporter", 64, "A"),
        tile("Tile_Teleporter", 128, "unpaired"),
    ];
    level.layers.items = vec![
        tile("Tile_Item_TimeUp", 64, ""),
        tile("Tile_Item_Key", 128, ""),
    ];
    level
        .layers
        .messages
        .push(tile("Tile_Message", 64, "Welcome"));
    let mut game = Game::new(&level);
    idle(&mut game, &level, 30);
    assert_eq!((game.player.x, game.remaining), (64., 75 * 60 - 30));
    assert_eq!(game.message, "Welcome");
    game.player.x = 128.;
    idle(&mut game, &level, 60);
    assert_eq!((game.player.x, game.keys), (128., 1));
    assert!(game.message.is_empty());
    game.player.x = 64.;
    idle(&mut game, &level, 1);
    assert_eq!((game.player.x, game.remaining), (0., 75 * 60 - 91));
}

#[test]
fn tutorial_finishes_at_the_sign_even_with_live_guards() {
    let data = std::fs::read("levels/Tutorial Level.arr").unwrap();
    let level = Level::from_arr("Tutorial Level", &data).unwrap();
    let mut game = Game::new(&level);
    assert_eq!(game.remaining, 400 * 60);
    idle(&mut game, &level, 1);
    assert!(game.message.starts_with("Use WASD"));
    game.player = Vec2::new(3008., 1712.);
    idle(&mut game, &level, 1);
    assert_eq!(game.kills, 0);
    assert_eq!(game.outcome, Some(Outcome::Trained));
}

#[test]
fn empty_practice_map_times_out_instead_of_instantly_clearing() {
    let data = std::fs::read("levels/Big run.arr").unwrap();
    let level = Level::from_arr("Big run", &data).unwrap();
    let mut game = Game::new(&level);
    idle(&mut game, &level, 60 * 60 - 1);
    assert_eq!(game.outcome, None);
    idle(&mut game, &level, 1);
    assert_eq!(game.outcome, Some(Outcome::Timeout));
}

#[test]
fn fast_projectile_cannot_skip_a_guard_or_count_one_twice() {
    let mut level = corridor();
    // A 15px step from 105 to 120 misses the first guard at both endpoints.
    level.layers.enemies = vec![tile("Tile_Enemy", 112, ""), tile("Tile_Enemy", 128, "")];
    let mut game = Game::new(&level);
    game.shots.push(Shot::new(game.player, 0., Weapon::Rifle));
    idle(&mut game, &level, 8);
    assert_eq!((game.kills, game.outcome), (1, None));
    idle(&mut game, &level, 1);
    assert_eq!((game.kills, game.outcome), (2, Some(Outcome::Cleared)));
}

#[test]
fn one_guard_hit_ends_play_and_freezes_the_clock() {
    let mut level = corridor();
    let mut guard = tile("Tile_Enemy", 32, "");
    guard.rotation = 180.;
    level.layers.enemies.push(guard);
    let mut game = Game::new(&level);
    idle(&mut game, &level, 60);
    assert_eq!(game.outcome, Some(Outcome::Dead));
    let state = (game.remaining, game.player, game.gun.ammo);
    game.step(&level, Vec2::X, Vec2::X, true);
    assert_eq!(state, (game.remaining, game.player, game.gun.ammo));
    assert_eq!(game.sounds, 0);
}
