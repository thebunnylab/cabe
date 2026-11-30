//! The packing: which volumes go where in the cargo bay.
//!
//! The bay is a box. `x` runs along its length, from the wall behind the
//! cab (0) to the door; `y` is up from the floor; `z` runs across its
//! width. Every measure is a whole number of millimetres, so two volumes
//! that touch share an exact face and no test here needs a tolerance.
//!
//! The method is a greedy one, the kind a person who loads a truck uses:
//! the largest volumes go first, each one as deep in the bay as it fits,
//! in columns that fill the back wall before the load moves toward the
//! door. A volume lies on the floor or on other volumes that hold at
//! least [`SUPPORT`] of its base: nothing floats, and nothing hangs by a
//! corner. The order the volumes are placed in is the order to load them.

/// The inside of the cargo bay, in millimetres.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bay {
    pub length: i32,
    pub width: i32,
    pub height: i32,
}

impl Bay {
    /// The bay's volume in cubic metres.
    pub fn cubic_metres(self) -> f64 {
        cubic_metres(self.length, self.width, self.height)
    }
}

/// One kind of volume and how many of it there are, in millimetres.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub name: String,
    pub length: i32,
    pub width: i32,
    pub height: i32,
    pub quantity: u32,
    /// The volume travels standing (a fridge, a washing machine): it may
    /// turn on the floor, and its height stays its height.
    pub upright: bool,
}

/// A volume in its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placed {
    /// The index of its kind in the list the plan was made from.
    pub item: usize,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    /// Its size along `x`, `y` and `z`, as it was turned.
    pub length: i32,
    pub height: i32,
    pub width: i32,
}

impl Placed {
    fn overlaps_floor(&self, x: i32, z: i32, length: i32, width: i32) -> i64 {
        let along = (self.x + self.length).min(x + length) - self.x.max(x);
        let across = (self.z + self.width).min(z + width) - self.z.max(z);
        if along > 0 && across > 0 { along as i64 * across as i64 } else { 0 }
    }
}

/// The answer: what was placed, in loading order, and what stayed out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    pub placed: Vec<Placed>,
    /// How many of each kind did not fit, by the kind's index.
    pub left: Vec<u32>,
}

impl Plan {
    /// Whether every volume is in the bay.
    pub fn fits(&self) -> bool {
        self.left.iter().all(|left| *left == 0)
    }

    /// The volume of what was placed, in cubic metres.
    pub fn cubic_metres(&self) -> f64 {
        self.placed.iter().map(|placed| cubic_metres(placed.length, placed.width, placed.height)).sum()
    }

    /// How far the load reaches from the back wall, in millimetres.
    pub fn reach(&self) -> i32 {
        self.placed.iter().map(|placed| placed.x + placed.length).max().unwrap_or(0)
    }
}

/// The share of a volume's base that must rest on what is under it.
pub const SUPPORT: f64 = 0.7;

/// The most volumes one plan places. The page stays quick with them; a
/// load past this is a job for a list, not for a picture.
pub const MOST: usize = 600;

fn cubic_metres(length: i32, width: i32, height: i32) -> f64 {
    length as f64 * width as f64 * height as f64 / 1e9
}

/// The ways a volume may be turned: `(length, height, width)`.
fn turns(item: &Item) -> Vec<(i32, i32, i32)> {
    let (l, w, h) = (item.length, item.width, item.height);
    let all: &[(i32, i32, i32)] = if item.upright {
        &[(l, h, w), (w, h, l)]
    } else {
        &[(l, h, w), (w, h, l), (l, w, h), (h, w, l), (w, l, h), (h, l, w)]
    };
    let mut turns = Vec::with_capacity(all.len());
    for turn in all {
        if !turns.contains(turn) {
            turns.push(*turn);
        }
    }
    turns
}

/// Where a volume of this footprint comes to rest at `(x, z)`: the height
/// of its base, or `None` when what is under it does not hold it.
fn rest(placed: &[Placed], x: i32, z: i32, length: i32, width: i32) -> Option<i32> {
    let mut base = 0;
    for other in placed {
        if other.overlaps_floor(x, z, length, width) > 0 {
            base = base.max(other.y + other.height);
        }
    }
    if base == 0 {
        return Some(0);
    }
    let held: i64 = placed
        .iter()
        .filter(|other| other.y + other.height == base)
        .map(|other| other.overlaps_floor(x, z, length, width))
        .sum();
    let floor = length as i64 * width as i64;
    (held as f64 >= floor as f64 * SUPPORT).then_some(base)
}

/// Places the volumes in the bay.
pub fn pack(bay: Bay, items: &[Item]) -> Plan {
    let mut plan = Plan { placed: Vec::new(), left: vec![0; items.len()] };

    // one entry per volume, the largest first; equal ones keep the
    // order of the list, so a kind stays together
    let mut units: Vec<usize> = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let valid = item.length > 0 && item.width > 0 && item.height > 0;
        for _ in 0..item.quantity {
            if valid && units.len() < MOST {
                units.push(index);
            } else {
                plan.left[index] += 1;
            }
        }
    }
    let volume = |index: &usize| {
        let item = &items[*index];
        item.length as i64 * item.width as i64 * item.height as i64
    };
    units.sort_by(|a, b| volume(b).cmp(&volume(a)).then(a.cmp(b)));

    // the corners a volume may be pushed into, deepest first
    let mut corners: Vec<(i32, i32)> = vec![(0, 0)];

    for index in units {
        let mut best: Option<(i32, i32, i32, (i32, i32, i32))> = None;
        for turn in turns(&items[index]) {
            let (length, height, width) = turn;
            if length > bay.length || height > bay.height || width > bay.width {
                continue;
            }
            for &(x, z) in &corners {
                // the corners are sorted: past the best `x`, nothing wins
                if let Some((best_x, best_z, _, _)) = best
                    && (x, z) > (best_x, best_z)
                {
                    break;
                }
                if x + length > bay.length || z + width > bay.width {
                    continue;
                }
                let Some(y) = rest(&plan.placed, x, z, length, width) else { continue };
                if y + height > bay.height {
                    continue;
                }
                let better = match best {
                    None => true,
                    Some((best_x, best_z, best_y, best_turn)) => (x, z, y, length) < (best_x, best_z, best_y, best_turn.0),
                };
                if better {
                    best = Some((x, z, y, turn));
                }
                break;
            }
        }
        let Some((x, z, y, (length, height, width))) = best else {
            plan.left[index] += 1;
            continue;
        };
        plan.placed.push(Placed { item: index, x, y, z, length, height, width });
        for corner in [(x, z), (x + length, z), (x, z + width), (x + length, 0), (0, z + width)] {
            if corner.0 < bay.length && corner.1 < bay.width && !corners.contains(&corner) {
                corners.push(corner);
            }
        }
        corners.sort_unstable();
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(name: &str, length: i32, width: i32, height: i32, quantity: u32) -> Item {
        Item { name: name.into(), length, width, height, quantity, upright: false }
    }

    fn check(bay: Bay, items: &[Item], plan: &Plan) {
        let total: u32 = items.iter().map(|item| item.quantity).sum();
        let left: u32 = plan.left.iter().sum();
        assert_eq!(plan.placed.len() as u32 + left, total, "every volume is placed or left");
        for (n, a) in plan.placed.iter().enumerate() {
            assert!(a.x >= 0 && a.y >= 0 && a.z >= 0, "inside the bay: {a:?}");
            assert!(a.x + a.length <= bay.length && a.y + a.height <= bay.height && a.z + a.width <= bay.width, "inside the bay: {a:?}");
            let mut sides = [a.length, a.width, a.height];
            let mut own = [items[a.item].length, items[a.item].width, items[a.item].height];
            sides.sort_unstable();
            own.sort_unstable();
            assert_eq!(sides, own, "a turn keeps the measures");
            for b in &plan.placed[..n] {
                let apart = a.x + a.length <= b.x
                    || b.x + b.length <= a.x
                    || a.y + a.height <= b.y
                    || b.y + b.height <= a.y
                    || a.z + a.width <= b.z
                    || b.z + b.width <= a.z;
                assert!(apart, "two volumes share space: {a:?} {b:?}");
            }
            if a.y > 0 {
                let held: i64 = plan.placed[..n]
                    .iter()
                    .filter(|b| b.y + b.height == a.y)
                    .map(|b| b.overlaps_floor(a.x, a.z, a.length, a.width))
                    .sum();
                assert!(held as f64 >= a.length as f64 * a.width as f64 * SUPPORT, "a volume floats: {a:?}");
            }
        }
    }

    #[test]
    fn eight_cubes_fill_a_cube() {
        let bay = Bay { length: 1000, width: 1000, height: 1000 };
        let items = [item("cube", 500, 500, 500, 8)];
        let plan = pack(bay, &items);
        check(bay, &items, &plan);
        assert!(plan.fits());
        assert_eq!(plan.placed.len(), 8);
        assert!((plan.cubic_metres() - bay.cubic_metres()).abs() < 1e-9);
    }

    #[test]
    fn a_ninth_cube_stays_out() {
        let bay = Bay { length: 1000, width: 1000, height: 1000 };
        let items = [item("cube", 500, 500, 500, 9)];
        let plan = pack(bay, &items);
        check(bay, &items, &plan);
        assert_eq!(plan.left, [1]);
        assert!(!plan.fits());
    }

    #[test]
    fn a_volume_turns_to_fit() {
        // too long to lie along the width, it fits standing on its end
        let bay = Bay { length: 600, width: 600, height: 2000 };
        let items = [item("plank", 1800, 500, 500, 1)];
        let plan = pack(bay, &items);
        check(bay, &items, &plan);
        assert!(plan.fits());
        assert_eq!(plan.placed[0].height, 1800);
    }

    #[test]
    fn an_upright_volume_never_lies_down() {
        let bay = Bay { length: 2000, width: 2000, height: 1000 };
        let mut fridge = item("fridge", 700, 700, 1700, 1);
        fridge.upright = true;
        let plan = pack(bay, std::slice::from_ref(&fridge));
        assert_eq!(plan.left, [1], "it would fit lying down, and it may not");
        fridge.upright = false;
        assert!(pack(bay, &[fridge]).fits());
    }

    #[test]
    fn a_mixed_load_is_sound() {
        let bay = Bay { length: 2800, width: 1800, height: 1800 };
        let mut fridge = item("fridge", 700, 700, 1700, 1);
        fridge.upright = true;
        let items = [
            item("small", 300, 300, 300, 40),
            item("medium", 500, 400, 400, 18),
            item("large", 600, 500, 500, 9),
            fridge,
            item("mattress", 1880, 1380, 250, 1),
            item("odd", 730, 410, 290, 7),
        ];
        let plan = pack(bay, &items);
        check(bay, &items, &plan);
        assert!(plan.fits(), "left out: {:?}", plan.left);
        assert!(plan.reach() <= bay.length);
    }

    #[test]
    fn the_load_starts_at_the_back_wall() {
        let bay = Bay { length: 5000, width: 2000, height: 2000 };
        let items = [item("box", 500, 500, 500, 16)];
        let plan = pack(bay, &items);
        check(bay, &items, &plan);
        assert_eq!(plan.reach(), 500, "sixteen boxes are one wall, four by four");
    }

    #[test]
    fn nothing_and_nonsense_are_harmless() {
        let bay = Bay { length: 1000, width: 1000, height: 1000 };
        assert!(pack(bay, &[]).fits());
        let items = [item("flat", 0, 100, 100, 3), item("huge", 5000, 100, 100, 1)];
        let plan = pack(bay, &items);
        check(bay, &items, &plan);
        assert_eq!(plan.left, [3, 1]);
    }
}
