use super::generate;
use crate::{
    art,
    map::{center, grid, Map},
};
use glam::IVec2;
use std::collections::HashSet;

fn seeds() -> impl Iterator<Item = u32> {
    // Check adjacent inputs as well as seeds spread over the u32 range.
    (0..512)
        .chain((1..=256).map(|n| n * 0x00ff_ffff))
        .chain([1 << 31, u32::MAX])
}

#[test]
fn same_seed_replays_exactly_and_different_seeds_change_the_layout() {
    let mut layouts = HashSet::new();
    for seed in seeds() {
        let level = generate(seed);
        assert!(level == generate(seed), "unstable seed {seed}");
        // Ignore art, object order, and translations of the same floor plan.
        let mut walls: Vec<_> = level.layers.walls.iter().map(|o| grid(o.pos)).collect();
        walls.sort_unstable_by_key(|p| (p.x, p.y));
        let origin = walls[0];
        layouts.insert(walls.into_iter().map(|p| p - origin).collect::<Vec<_>>());
    }
    assert!(
        layouts.len() >= 64,
        "only {} distinct layouts",
        layouts.len()
    );
}

fn remove_region(cells: &mut HashSet<IVec2>, start: IVec2) {
    let mut stack = vec![start];
    while let Some(p) = stack.pop() {
        if cells.remove(&p) {
            stack.extend([p + IVec2::X, p - IVec2::X, p + IVec2::Y, p - IVec2::Y]);
        }
    }
}

#[test]
fn compact_rooms_have_safe_starts_and_connected_walkable_interiors() {
    for seed in seeds() {
        let level = generate(seed);
        let l = &level.layers;
        assert_eq!(l.player.len(), 1, "seed {seed}");
        assert!((3..=10).contains(&l.enemies.len()), "seed {seed}");
        assert!(!l.items.is_empty(), "seed {seed}");
        let spawn = l.player[0].pos;
        let mut map = Map::new(&level);
        let (mut min, mut max) = (grid(spawn), grid(spawn));
        let mut occupied = HashSet::new();
        let mut floors = HashSet::new();
        for objects in [
            &l.floors,
            &l.walls,
            &l.furniture,
            &l.items,
            &l.player,
            &l.enemies,
            &l.messages,
            &l.teleporters,
        ] {
            for o in objects {
                let p = grid(o.pos);
                assert_eq!(center(p), o.pos, "seed {seed}: {o:?}");
                assert_ne!(art::tile(&o.kind), 0, "seed {seed}: {o:?}");
                min = min.min(p);
                max = max.max(p);
                if matches!(
                    o.kind.as_str(),
                    "Tile_Message" | "Tile_Teleporter" | "Tile_Timer"
                ) {
                    continue;
                }
                let layer = if o.kind.starts_with("Tile_Floor_") {
                    &mut floors
                } else {
                    &mut occupied
                };
                assert!(layer.insert(p), "seed {seed}: duplicate at {p}");
            }
        }
        assert!(
            (max - min).max_element() < 40,
            "seed {seed}: {min} to {max}"
        );
        for guard in &l.enemies {
            assert!(!map.visible(guard.pos, spawn), "seed {seed}: {guard:?}");
        }
        for o in l.player.iter().chain(&l.enemies).chain(&l.items) {
            assert!(map.walkable(o.pos), "seed {seed}: {o:?}");
            assert!(floors.contains(&grid(o.pos)), "seed {seed}: {o:?}");
        }

        let mut doors = Vec::new();
        for wall in &l.walls {
            let p = grid(wall.pos);
            let floor = floors.remove(&p);
            match wall.kind.as_str() {
                "Tile_Door Locked" => panic!("seed {seed}: locked door at {p}"),
                "Tile_Wall" => assert!(!floor, "seed {seed}: floor inside wall at {p}"),
                kind if kind.starts_with("Tile_Door") => doors.push(p),
                _ => {}
            }
        }
        // Count rooms with all furniture removed and all doors closed.
        let mut interiors = floors.clone();
        let mut rooms = 0;
        while let Some(&start) = interiors.iter().next() {
            remove_region(&mut interiors, start);
            rooms += 1;
        }
        assert!((4..=7).contains(&rooms), "seed {seed}: {rooms} rooms");
        for o in &l.furniture {
            if o.kind != "Tile_Timer" {
                assert!(!map.walkable(o.pos), "seed {seed}: {o:?}");
                assert!(floors.remove(&grid(o.pos)), "seed {seed}: {o:?}");
            }
        }
        // Walk through each doorway with zero keys using actual player collisions.
        for door in doors {
            let axis = [IVec2::X, IVec2::Y]
                .into_iter()
                .find(|&d| floors.contains(&(door - d)) && floors.contains(&(door + d)))
                .unwrap_or_else(|| panic!("seed {seed}: blocked door at {door}"));
            let mut pos = center(door - axis);
            for _ in 0..16 {
                pos = map.step_player(pos, axis.as_vec2() * 2., &mut 0);
            }
            assert_eq!(pos, center(door + axis), "seed {seed}: {door}");
            floors.insert(door);
        }
        remove_region(&mut floors, grid(spawn));
        assert!(
            floors.is_empty(),
            "seed {seed}: inaccessible tile {:?}",
            floors.iter().next()
        );
    }
}
