//! Short indoor layouts. Grow a connected set of rooms, cut passages in
//! shared walls, then furnish the interiors without blocking the passages.
use crate::{
    level::{Layers, Level, Object},
    map::center,
};
use glam::{ivec2, IVec2};
use std::collections::BTreeMap;

#[cfg(test)]
mod tests;

// SplitMix64 keeps nearby seeds distinct. Use integer choices only, and
// never let iteration order or the simulation's RNG influence a layout.
struct Dice(u64);
impl Dice {
    fn index(&mut self, len: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut n = self.0;
        n = (n ^ (n >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        n = (n ^ (n >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((n ^ (n >> 31)) % len as u64) as usize
    }
    fn pick<T: Copy>(&mut self, choices: &[T]) -> T {
        choices[self.index(choices.len())]
    }
}

fn object(p: IVec2, kind: &str, turn: i32) -> Object {
    Object {
        pos: center(p),
        kind: kind.into(),
        rotation: (turn.rem_euclid(4) * 90) as f32,
        text: String::new(),
    }
}

// A slot shares its width with the rest of its column and its height with
// the rest of its row. This gives adjacent rooms a single shared wall.
#[derive(Clone, Copy)]
struct Room {
    slot: IVec2,
    origin: IVec2,
    size: IVec2,
}

impl Room {
    fn at(slot: IVec2, widths: &[i32], heights: &[i32]) -> Self {
        let x = slot.x as usize;
        let y = slot.y as usize;
        let origin = ivec2(
            1 + slot.x + widths[..x].iter().sum::<i32>(),
            1 + slot.y + heights[..y].iter().sum::<i32>(),
        );
        Self {
            slot,
            origin,
            size: ivec2(widths[x], heights[y]),
        }
    }

    fn perimeter(self, walls: &mut Walls) {
        for y in -1..=self.size.y {
            for x in -1..=self.size.x {
                if x == -1 || x == self.size.x || y == -1 || y == self.size.y {
                    let p = self.origin + ivec2(x, y);
                    walls.insert(p.into(), object(p, "Tile_Wall", 0));
                }
            }
        }
    }

    fn connect(self, other: Room, required: bool, dice: &mut Dice, walls: &mut Walls) {
        let across = self.slot.x != other.slot.x;
        let (axis, span) = if across {
            (IVec2::Y, self.size.y)
        } else {
            (IVec2::X, self.size.x)
        };
        let start = self.origin.max(other.origin) - if across { IVec2::X } else { IVec2::Y };
        let p = start + axis * (1 + dice.index((span - 2) as usize) as i32);
        let kind = if required || dice.index(2) == 0 {
            dice.pick(&["Tile_Door1", "Tile_Door2", "Tile_Door3"])
        } else {
            "Tile_Destructible Wall"
        };
        walls.insert(
            p.into(),
            object(
                p,
                kind,
                i32::from(across && kind != "Tile_Destructible Wall"),
            ),
        );
        // Only internal windows between occupied rooms. The entry room is
        // always opaque, even for seeds with a shortcut across a corner.
        if self.slot != ENTRY && other.slot != ENTRY && dice.index(2) == 0 {
            let q = start
                + axis
                    * if (p - start).element_sum() <= span / 2 {
                        span - 2
                    } else {
                        1
                    };
            if (q - p).abs().element_sum() >= 2 {
                walls.insert(q.into(), object(q, "Tile_Window", 0));
            }
        }
    }
}

const ENTRY: IVec2 = ivec2(1, 1);
const DIRECTIONS: [IVec2; 4] = [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y];
type Walls = BTreeMap<(i32, i32), Object>;

struct Style {
    floor: &'static str,
    back: &'static [&'static str],
    accent: &'static str,
    // Pieces are (column, row, sprite, counterclockwise quarter turns).
    island: &'static [(i32, i32, &'static str, i32)],
}

const STYLES: [Style; 7] = [
    Style {
        floor: "Tile_Floor_Checkered",
        back: &[
            "Tile_Refrigerator",
            "Tile_Countertop",
            "Tile_Sink",
            "Tile_Stove",
        ],
        accent: "Tile_Stool",
        island: &[
            (0, 0, "Tile_Countertop", 0),
            (1, 0, "Tile_Countertop", 0),
            (2, 0, "Tile_Countertop", 0),
            (0, 1, "Tile_Stool", 2),
            (2, 1, "Tile_Stool", 2),
        ],
    },
    Style {
        floor: "Tile_Floor_Wood",
        back: &[
            "Tile_Bookshelf",
            "Tile_Bookshelf",
            "Tile_Lamp",
            "Tile_Bookshelf",
        ],
        accent: "Tile_Chair",
        island: &[
            (0, 0, "Tile_Bookshelf", 0),
            (1, 0, "Tile_Bookshelf", 0),
            (2, 0, "Tile_Lamp", 0),
        ],
    },
    Style {
        floor: "Tile_Floor_Carpet",
        back: &[
            "Tile_End Table",
            "Tile_Sofa Straight",
            "Tile_Sofa Straight",
            "Tile_End Table",
        ],
        accent: "Tile_Planter",
        island: &[
            (0, 0, "Tile_Table Top Corner", 0),
            (1, 0, "Tile_Table Top Corner", 3),
            (0, 1, "Tile_Table Bottom L", 0),
            (1, 1, "Tile_Table Bottom R", 0),
        ],
    },
    Style {
        floor: "Tile_Floor_Hatched 2",
        back: &["Tile_Barrel", "Tile_Barrel", "Tile_Barrel"],
        accent: "Tile_Barrel",
        island: &[
            (0, 0, "Tile_Barrel", 0),
            (0, 1, "Tile_Barrel", 0),
            (1, 1, "Tile_Barrel", 0),
        ],
    },
    Style {
        floor: "Tile_Floor_Shag",
        back: &["Tile_Dresser", "Tile_Television", "Tile_Dresser"],
        accent: "Tile_Vase",
        island: &[
            (0, 0, "Tile_Bed Head L", 0),
            (1, 0, "Tile_Bed Head R", 0),
            (0, 1, "Tile_Bed Foot L", 0),
            (1, 1, "Tile_Bed Foot R", 0),
        ],
    },
    Style {
        floor: "Tile_Floor_Brick",
        back: &[
            "Tile_Planter",
            "Tile_Fireplace L",
            "Tile_Fireplace R",
            "Tile_Planter",
        ],
        accent: "Tile_Lamp",
        island: &[
            (0, 0, "Tile_Chair2", 1),
            (1, 0, "Tile_End Table", 0),
            (2, 0, "Tile_Chair2", 3),
        ],
    },
    Style {
        floor: "Tile_Floor_Hatched",
        back: &["Tile_Piano L", "Tile_Piano R", "Tile_Planter"],
        accent: "Tile_Stool",
        island: &[
            (0, 0, "Tile_End Table", 0),
            (1, 0, "Tile_Sofa Straight", 0),
            (2, 0, "Tile_Sofa Straight", 0),
            (3, 0, "Tile_End Table", 0),
        ],
    },
];

// Place a whole set, rotated together, inside the room's walking ring.
fn island(room: Room, style: &Style, dice: &mut Dice, l: &mut Layers, open: &mut Vec<IVec2>) {
    let mut size = IVec2::ZERO;
    for &(x, y, _, _) in style.island {
        size = size.max(ivec2(x + 1, y + 1));
    }
    let space = room.size - IVec2::splat(4);
    let sideways = ivec2(size.y, size.x);
    let rotate = if size.cmple(space).all() {
        sideways.cmple(space).all() && dice.index(2) == 0
    } else if sideways.cmple(space).all() {
        true
    } else {
        return;
    };
    let slack = space - if rotate { sideways } else { size };
    let corner = room.origin
        + IVec2::splat(2)
        + ivec2(
            dice.index(slack.x as usize + 1) as i32,
            dice.index(slack.y as usize + 1) as i32,
        );
    for &(x, y, piece, turn) in style.island {
        let pos = corner
            + if rotate {
                ivec2(size.y - 1 - y, x)
            } else {
                ivec2(x, y)
            };
        l.furniture
            .push(object(pos, piece, turn - i32::from(rotate)));
        open.retain(|&p| p != pos);
    }
}

fn furnish(room: Room, style: &Style, walls: &Walls, dice: &mut Dice, l: &mut Layers) {
    let Room { origin, size, .. } = room;
    let entry = room.slot == ENTRY;
    let mid = size / 2;
    let approach = |p: IVec2| {
        DIRECTIONS.iter().any(|&d| {
            walls
                .get(&(p + d).into())
                .is_some_and(|o| o.kind != "Tile_Wall")
        })
    };
    // Fit whole sets along an uninterrupted stretch of wall. In narrow
    // rooms with two openings we can still fit a piano or fireplace pair.
    let mut row = style.back;
    let spans = |len: i32| {
        (0..=size.x - len)
            .filter(|&x| (x..x + len).all(|i| !approach(origin + ivec2(i, 0))))
            .collect::<Vec<_>>()
    };
    let mut starts = spans(row.len() as i32);
    if starts.is_empty() {
        let first = (row.len() - 2) / 2;
        row = &row[first..first + 2];
        starts = spans(2);
    }
    let start_x = dice.pick(&starts);
    let mut open = vec![];
    for y in 0..size.y {
        for x in 0..size.x {
            let local = ivec2(x, y);
            let p = origin + local;
            l.floors.push(object(p, style.floor, 0));
            // Leave the approaches to doors, shortcuts and windows empty.
            if approach(p) {
                continue;
            }
            // Keep an open ring one tile in from every wall. Edge fixtures
            // and a small freestanding island can never cut that ring.
            if y == 0 && x >= start_x && x - start_x < row.len() as i32 {
                l.furniture.push(object(p, row[(x - start_x) as usize], 0));
            } else if y == size.y - 1 && (x == 0 || x == size.x - 1) {
                l.furniture.push(object(p, style.accent, 0));
            } else if (x == 0 || x == size.x - 1)
                && (2..size.y - 2).contains(&y)
                && dice.index(3) == 0
            {
                l.furniture
                    .push(object(p, style.accent, if x == 0 { 1 } else { -1 }));
            } else if x > 0 && x < size.x - 1 && y > 0 && y < size.y - 1 {
                open.push(p);
            }
        }
    }
    let weapons = [
        "Tile_Item_Pistol",
        "Tile_Item_Auto Pistol",
        "Tile_Item_Rifle",
        "Tile_Item_Shotgun",
    ];
    if entry {
        l.player.push(object(origin + mid, "Tile_Player_Start", 0));
        open.retain(|p| (*p - origin - mid).abs().max_element() == 2);
        l.items
            .push(object(dice.pick(&open), dice.pick(&weapons), 0));
        return;
    }
    island(room, style, dice, l, &mut open);
    let count = if size.x * size.y >= 49 && l.enemies.len() < 7 && dice.index(2) == 0 {
        2
    } else {
        1
    };
    for _ in 0..count {
        let p = open.swap_remove(dice.index(open.len()));
        l.enemies
            .push(object(p, "Tile_Enemy", dice.index(4) as i32));
        open.retain(|q| (*q - p).abs().max_element() > 1);
    }
    if dice.index(2) == 0 && !open.is_empty() {
        let kind = if dice.index(3) == 0 {
            "Tile_Item_TimeUp"
        } else {
            dice.pick(&weapons)
        };
        l.items.push(object(dice.pick(&open), kind, 0));
    }
}

/// Generate a reproducible mission using only the original game's tile types.
pub fn generate(seed: u32) -> Level {
    let mut dice = Dice(u64::from(seed));
    let mut lengths = || [0; 3].map(|_| 6 + dice.index(4) as i32);
    let widths = lengths();
    let heights = lengths();
    let mut rooms = vec![Room::at(ENTRY, &widths, &heights)];
    let count = 4 + dice.index(4);
    let mut links = vec![];
    while rooms.len() < count {
        let mut frontier = vec![];
        for (i, room) in rooms.iter().enumerate() {
            for d in DIRECTIONS {
                let slot = room.slot + d;
                if slot.min_element() >= 0
                    && slot.max_element() < 3
                    && !rooms.iter().any(|r| r.slot == slot)
                {
                    frontier.push((i, slot));
                }
            }
        }
        let (parent, slot) = dice.pick(&frontier);
        links.push(parent);
        rooms.push(Room::at(slot, &widths, &heights));
    }
    let mut walls = Walls::new();
    for room in &rooms {
        room.perimeter(&mut walls);
    }
    // Each new room gets a normal door to its parent. Other neighbors
    // get a second route or breakable shortcut, never a required obstacle.
    for (i, &room) in rooms.iter().enumerate().skip(1) {
        for (j, &other) in rooms[..i].iter().enumerate() {
            if (room.slot - other.slot).abs().element_sum() == 1 {
                room.connect(other, links[i - 1] == j, &mut dice, &mut walls);
            }
        }
    }
    let mut layers = Layers::default();
    let mut styles = STYLES.iter().collect::<Vec<_>>();
    for room in rooms {
        let style = styles.swap_remove(dice.index(styles.len()));
        furnish(room, style, &walls, &mut dice, &mut layers);
    }
    layers.walls = walls.into_values().collect();
    Level {
        name: format!("Seed {seed}"),
        layers,
    }
}
