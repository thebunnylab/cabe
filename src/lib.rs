//! Cabe? — does the load fit in the vehicle?
//!
//! The page has two halves. On the left, the vehicle and the list of
//! volumes. On the right, the answer, the load drawn in the bay, and a
//! slider that loads it one volume at a time. The packing is in
//! [`pack`]; the vehicles are in [`vehicles`]; this file is the page.

#![forbid(unsafe_code)]

pub mod pack;
pub mod vehicles;

use bunny_ui::prelude::*;
use bunny_ui::world::{
    Background, Camera, EntitySpec, Light, LineStyle, Lines, Material, Mesh, OrbitLimits, Quality, World, WorldStyle, scene_view, vec3,
};

use pack::{Bay, Item, Plan};
use vehicles::VEHICLES;

/// The longest side of the bay in the picture, in the world's units. The
/// bay is scaled to this, so one camera frames a small van and a 40-foot
/// container alike.
const SPAN: f64 = 4.0;

/// A slider value that means "every volume": the picture follows the
/// list as it grows.
const ALL: f64 = 1e9;

const INK: Color = Color::hex(0x1B2330);
const MUTED: Color = Color::hex(0x6B7686);
const PAPER: Color = Color::hex(0xF4F5F8);
const CARD: Color = Color::hex(0xFFFFFF);
const GOOD: Color = Color::hex(0x12805C);
const GOOD_SOFT: Color = Color::hex(0xDFF5EC);
const BAD: Color = Color::hex(0xB42318);
const BAD_SOFT: Color = Color::hex(0xFDE7E4);
const FLOOR: Color = Color::hex(0xC9CED8);
const GROUND: Color = Color::hex(0xE9ECF1);

/// One colour per kind of volume, in the order of the list.
const PALETTE: [Color; 8] = [
    Color::hex(0xF28C28),
    Color::hex(0x3B82F6),
    Color::hex(0x10B981),
    Color::hex(0xE5484D),
    Color::hex(0x8B5CF6),
    Color::hex(0xEAB308),
    Color::hex(0x06B6D4),
    Color::hex(0xEC4899),
];

fn colour(item: usize) -> Color {
    PALETTE[item % PALETTE.len()]
}

thread_local! {
    /// The shapes every entity shares: one cube, one square, their
    /// edges. A volume is the cube, scaled — so a load of five hundred
    /// volumes is one mesh on the GPU.
    static SHAPES: Shapes = Shapes::new();
}

struct Shapes {
    cube: Mesh,
    cube_edges: Lines,
    square: Mesh,
}

impl Shapes {
    fn new() -> Shapes {
        let cube = Mesh::cuboid(1.0, 1.0, 1.0);
        let cube_edges = cube.edges(30.0);
        Shapes { cube, cube_edges, square: Mesh::plane(1.0, 1.0) }
    }
}

/// A card: the content at the leading edge of a rounded box as wide as
/// its lane and as tall as the content.
trait Card: View + Sized {
    fn card(self, color: Color) -> impl View {
        vstack!(self, hstack!(spacer())).spacing(0.0).alignment(HorizontalAlignment::Leading).padding_length(14.0).background_color(color).corner_radius(12.0)
    }
}

impl<V: View> Card for V {}

/// `1850` → `1,85 m`.
fn metres(millimetres: i32) -> String {
    format!("{:.2} m", millimetres as f64 / 1000.0).replace('.', ",")
}

/// `3.14` → `3,1 m³`.
fn cubic(metres: f64) -> String {
    format!("{metres:.1} m³").replace('.', ",")
}

/// `500` → `50`, `505` → `50,5`: millimetres as centimetres.
fn centimetres(millimetres: i32) -> String {
    if millimetres % 10 == 0 { format!("{}", millimetres / 10) } else { format!("{:.1}", millimetres as f64 / 10.0).replace('.', ",") }
}

/// What a person typed as centimetres, in millimetres: `50`, `50,5`.
fn typed_centimetres(text: &str) -> Option<i32> {
    let value: f64 = text.trim().replace(',', ".").parse().ok()?;
    (value.is_finite() && value > 0.0 && value < 100_000.0).then(|| (value * 10.0).round() as i32)
}

fn measures(item: &Item) -> String {
    format!("{} × {} × {} cm", centimetres(item.length), centimetres(item.width), centimetres(item.height))
}

/// The list the page opens with: a small move, one that does not fit in
/// the smallest vehicle — the first thing a visitor does is pick a
/// larger one.
fn first_load() -> Vec<Item> {
    let item = |name: &str, length, width, height, quantity, upright| Item { name: name.into(), length, width, height, quantity, upright };
    vec![
        item("Caixa P", 300, 300, 300, 24, false),
        item("Caixa M", 500, 400, 400, 12, false),
        item("Caixa G", 600, 500, 500, 6, false),
        item("Geladeira", 700, 700, 1700, 1, true),
        item("Máquina de lavar", 600, 650, 1000, 1, true),
        item("Colchão de casal", 1880, 1380, 250, 1, false),
    ]
}

#[derive(Clone, Copy)]
struct Planner {
    /// The index of the vehicle in [`VEHICLES`]; one past the last is
    /// the bay the visitor types.
    vehicle: State<usize>,
    own_length: State<String>,
    own_width: State<String>,
    own_height: State<String>,
    items: State<Vec<Item>>,
    /// How many volumes the picture shows, or [`ALL`].
    step: State<f64>,
    name: State<String>,
    length: State<String>,
    width: State<String>,
    height: State<String>,
    upright: State<bool>,
    world: World,
    camera: State<Camera>,
}

impl Planner {
    fn new() -> Planner {
        Planner {
            vehicle: State::new(0),
            own_length: State::new("300".to_string()),
            own_width: State::new("170".to_string()),
            own_height: State::new("180".to_string()),
            items: State::new(first_load()),
            step: State::new(ALL),
            name: State::new(String::new()),
            length: State::new(String::new()),
            width: State::new(String::new()),
            height: State::new(String::new()),
            upright: State::new(false),
            world: World::new(),
            camera: State::new(Camera::orbiting(vec3(0.0, 0.8, 0.0), 38.0, 24.0, 8.6)),
        }
    }

    fn bay(self) -> Bay {
        match VEHICLES.get(self.vehicle.get()) {
            Some(vehicle) => vehicle.bay,
            None => Bay {
                length: typed_centimetres(&self.own_length.get()).unwrap_or(0),
                width: typed_centimetres(&self.own_width.get()).unwrap_or(0),
                height: typed_centimetres(&self.own_height.get()).unwrap_or(0),
            },
        }
    }

    /// Makes the world show the bay and the first `shown` volumes.
    fn draw(self, bay: Bay, plan: &Plan, shown: usize) {
        let longest = bay.length.max(bay.width).max(bay.height).max(1) as f64;
        let k = SPAN / longest;
        let (length, width, height) = (bay.length as f64 * k, bay.width as f64 * k, bay.height as f64 * k);
        let gap = 0.012;
        SHAPES.with(|shapes| {
            let mut specs: Vec<(u64, EntitySpec)> = vec![
                (1, EntitySpec::light(Light::sun().toward(vec3(-0.6, -1.0, -0.45)).intensity(1.1).with_shadows())),
                (2, EntitySpec::light(Light::sky(Color::hex(0xDCE6F5), Color::hex(0x9AA3B2)))),
                (
                    3,
                    EntitySpec::model(shapes.square.clone(), Material::color(GROUND))
                        .scaled(vec3(60.0, 1.0, 60.0))
                        .at(vec3(0.0, -0.004, 0.0))
                        .not_pickable(),
                ),
                (
                    4,
                    EntitySpec::model(shapes.square.clone(), Material::color(FLOOR))
                        .scaled(vec3(length, 1.0, width))
                        .at(vec3(0.0, -0.002, 0.0))
                        .not_pickable(),
                ),
                (
                    5,
                    EntitySpec::lines(shapes.cube_edges.clone(), LineStyle::solid(Color::hex(0x55606F), 1.5))
                        .scaled(vec3(length, height, width))
                        .at(vec3(0.0, height * 0.5, 0.0)),
                ),
            ];
            for (n, placed) in plan.placed.iter().take(shown).enumerate() {
                let size = vec3(placed.length as f64 * k - gap, placed.height as f64 * k - gap, placed.width as f64 * k - gap);
                let centre = vec3(
                    (placed.x as f64 + placed.length as f64 * 0.5) * k - length * 0.5,
                    (placed.y as f64 + placed.height as f64 * 0.5) * k,
                    (placed.z as f64 + placed.width as f64 * 0.5) * k - width * 0.5,
                );
                // the volume that was loaded last stands out from its kind
                let tint = if n + 1 == shown && shown < plan.placed.len() { Color::WHITE } else { colour(placed.item) };
                specs.push((
                    1_000 + n as u64,
                    EntitySpec::model(shapes.cube.clone(), Material::color(tint).roughness(0.85)).scaled(size).at(centre).tagged(n as u64),
                ));
                specs.push((
                    1_000_000 + n as u64,
                    EntitySpec::lines(shapes.cube_edges.clone(), LineStyle::solid(Color::rgba(20, 24, 32, 150), 1.0)).scaled(size).at(centre),
                ));
            }
            self.world.sync(specs);
        });
    }

    fn vehicle_card(self, bay: Bay) -> impl View {
        let mut choices: Vec<(usize, &'static str)> = VEHICLES.iter().enumerate().map(|(index, vehicle)| (index, vehicle.name)).collect();
        choices.push((VEHICLES.len(), "Sob medida"));
        let own = self.vehicle.get() >= VEHICLES.len();
        let note = match VEHICLES.get(self.vehicle.get()) {
            Some(vehicle) => vehicle.note,
            None => "Comprimento, largura e altura internos, em cm.",
        };
        vstack!(
            text("Veículo").font(Font::Headline).foreground_color(INK),
            picker(self.vehicle.binding(), choices),
            own.then(|| {
                hstack!(
                    text_field("Compr.", self.own_length.binding()),
                    text_field("Largura", self.own_width.binding()),
                    text_field("Altura", self.own_height.binding()),
                )
                .spacing(8.0)
            }),
            text(format!(
                "{} × {} × {} · {}",
                metres(bay.length),
                metres(bay.width),
                metres(bay.height),
                cubic(bay.cubic_metres())
            ))
            .font(Font::Callout)
            .foreground_color(INK),
            text(note).font(Font::Caption).foreground_color(MUTED),
        )
        .spacing(8.0)
        .alignment(HorizontalAlignment::Leading)
        .card(CARD)
    }

    fn row(self, index: usize, item: &Item, left: u32) -> impl View + use<> {
        let items = self.items;
        let detail = if item.upright { format!("{} · só em pé", measures(item)) } else { measures(item) };
        hstack!(
            text("").frame(12.0, 34.0).background_color(colour(index)).corner_radius(3.0),
            vstack!(
                text(item.name.clone()).font(Font::Body).foreground_color(INK),
                text(detail).font(Font::Caption).foreground_color(MUTED),
                (left > 0).then(|| text(format!("{left} de fora")).font(Font::Caption).foreground_color(BAD)),
            )
            .spacing(2.0)
            .alignment(HorizontalAlignment::Leading),
            spacer(),
            button(text("−"), move || {
                items.update(|items| {
                    if let Some(item) = items.get_mut(index) {
                        item.quantity = item.quantity.saturating_sub(1);
                    }
                })
            }),
            text(format!("{}", item.quantity)).font(Font::Body).foreground_color(INK).frame_width(30.0),
            button(text("+"), move || {
                items.update(|items| {
                    if let Some(item) = items.get_mut(index) {
                        item.quantity = (item.quantity + 1).min(999);
                    }
                })
            }),
            button(text("✕"), move || {
                items.update(|items| {
                    if index < items.len() {
                        items.remove(index);
                    }
                })
            }),
        )
        .spacing(8.0)
    }

    fn load_card(self, items: &[Item], plan: &Plan) -> impl View + use<> {
        let rows: Vec<_> = items.iter().enumerate().map(|(index, item)| self.row(index, item, plan.left.get(index).copied().unwrap_or(0))).collect();
        let add = move || {
            let (Some(length), Some(width), Some(height)) = (
                typed_centimetres(&self.length.get()),
                typed_centimetres(&self.width.get()),
                typed_centimetres(&self.height.get()),
            ) else {
                return;
            };
            let name = self.name.get().trim().to_string();
            let name = if name.is_empty() { format!("Volume {}", self.items.with(Vec::len) + 1) } else { name };
            let upright = self.upright.get();
            self.items.update(|items| items.push(Item { name, length, width, height, quantity: 1, upright }));
            self.name.set(String::new());
            self.length.set(String::new());
            self.width.set(String::new());
            self.height.set(String::new());
            self.upright.set(false);
        };
        vstack!(
            text("Carga").font(Font::Headline).foreground_color(INK),
            vstack(rows).spacing(10.0),
            text("Novo volume (medidas em cm)").font(Font::Caption).foreground_color(MUTED),
            text_field("Nome", self.name.binding()),
            hstack!(
                text_field("Compr.", self.length.binding()),
                text_field("Largura", self.width.binding()),
                text_field("Altura", self.height.binding()),
            )
            .spacing(8.0),
            hstack!(toggle(text("Em pé"), self.upright.binding()), spacer(), button(text("Adicionar"), add)).spacing(8.0),
        )
        .spacing(10.0)
        .alignment(HorizontalAlignment::Leading)
        .card(CARD)
    }

    /// The smallest vehicle of the list that takes the whole load, when
    /// it is not the one in use: a larger one when the load is left out,
    /// a smaller one when there is room to spare.
    fn smallest_that_fits(self, items: &[Item]) -> Option<usize> {
        let total: u32 = items.iter().map(|item| item.quantity).sum();
        if total == 0 || total as usize > 300 {
            return None;
        }
        let mut order: Vec<usize> = (0..VEHICLES.len()).collect();
        order.sort_by(|a, b| VEHICLES[*a].bay.cubic_metres().total_cmp(&VEHICLES[*b].bay.cubic_metres()));
        let found = order.into_iter().find(|index| pack::pack(VEHICLES[*index].bay, items).fits())?;
        (found != self.vehicle.get()).then_some(found)
    }

    fn verdict(self, bay: Bay, items: &[Item], plan: &Plan) -> impl View + use<> {
        let total: u32 = items.iter().map(|item| item.quantity).sum();
        let fits = plan.fits() && total > 0;
        let share = if bay.cubic_metres() > 0.0 { plan.cubic_metres() / bay.cubic_metres() * 100.0 } else { 0.0 };
        let (title, detail) = if total == 0 {
            ("Sem carga".to_string(), "Adicione volumes na lista ao lado.".to_string())
        } else if fits {
            (
                "Cabe!".to_string(),
                format!(
                    "{} volumes · {} de {} ({share:.0}%) · a carga ocupa {} dos {} de comprimento",
                    plan.placed.len(),
                    cubic(plan.cubic_metres()),
                    cubic(bay.cubic_metres()),
                    metres(plan.reach()),
                    metres(bay.length),
                ),
            )
        } else {
            let out: Vec<String> =
                items.iter().zip(&plan.left).filter(|(_, left)| **left > 0).map(|(item, left)| format!("{left} × {}", item.name)).collect();
            (
                "Não cabe".to_string(),
                format!("Ficam de fora: {}. Entraram {} de {total} volumes ({share:.0}% do volume).", out.join(", "), plan.placed.len()),
            )
        };
        let (ink, soft) = if fits || total == 0 { (GOOD, GOOD_SOFT) } else { (BAD, BAD_SOFT) };
        let vehicle = self.vehicle;
        let advice = self.smallest_that_fits(items).map(|index| {
            let name = VEHICLES[index].name;
            let line = if fits { format!("Um veículo menor também leva tudo: {name}.") } else { format!("O menor veículo que leva tudo: {name}.") };
            hstack!(text(line).font(Font::Callout).foreground_color(INK), button(text("Usar este"), move || vehicle.set(index))).spacing(10.0)
        });
        vstack!(text(title).font(Font::Title).bold().foreground_color(ink), text(detail).font(Font::Callout).foreground_color(INK), advice)
            .spacing(4.0)
            .alignment(HorizontalAlignment::Leading)
            .card(soft)
    }

    fn steps(self, items: &[Item], plan: &Plan, shown: usize) -> impl View + use<> {
        let count = plan.placed.len();
        let step = self.step;
        let value = Binding::new(move || step.get().min(count as f64), move |value: f64| step.set(if value >= count as f64 { ALL } else { value.round() }));
        let range = SliderRange::new(0.0..=count.max(1) as f64).and_then(|range| range.with_step(1.0)).expect("zero to a count is a range");
        let line = match shown.checked_sub(1).and_then(|last| plan.placed.get(last)) {
            _ if shown == count => format!("Carga completa: {count} volumes, na ordem de carregar."),
            Some(placed) => {
                let item = &items[placed.item];
                let depth = if placed.x == 0 { "encostado no fundo" } else { "na fileira seguinte" };
                let level = if placed.y == 0 { "no piso" } else { "empilhado" };
                format!("{shown}º de {count}: {} — {depth}, {level}", item.name)
            }
            None => "Baú vazio. Arraste para carregar.".to_string(),
        };
        vstack!(
            hstack!(
                button(text("◀"), move || step.set((step.get().min(count as f64) - 1.0).max(0.0))),
                slider(value, range),
                button(text("▶"), move || {
                    let next = step.get().min(count as f64) + 1.0;
                    step.set(if next >= count as f64 { ALL } else { next })
                }),
            )
            .spacing(10.0),
            text(line).font(Font::Callout).foreground_color(INK),
        )
        .spacing(8.0)
        .alignment(HorizontalAlignment::Leading)
        .card(CARD)
    }
}

impl Component for Planner {
    fn body(self) -> impl View {
        let bay = self.bay();
        let items = self.items.get();
        let plan = pack::pack(bay, &items);
        let shown = (self.step.get().min(plan.placed.len() as f64)).max(0.0) as usize;
        self.draw(bay, &plan, shown);

        let scene = || {
            let style = WorldStyle {
                background: Background::Gradient { top: Color::hex(0xDCE6F5), bottom: Color::hex(0xF4F5F8) },
                quality: Quality::High,
                ..WorldStyle::default()
            };
            let limits = OrbitLimits { distance: (2.5, 20.0), pitch_degrees: (3.0, 88.0), ..OrbitLimits::default() };
            scene_view(self.world, self.camera).orbit().orbit_limits(limits).style(style).corner_radius(12.0)
        };
        let title = || {
            vstack!(
                text("Cabe?").font(Font::LargeTitle).bold().foreground_color(INK),
                text("A carga cabe no veículo? Veja antes de carregar.").font(Font::Callout).foreground_color(MUTED),
            )
            .spacing(2.0)
            .alignment(HorizontalAlignment::Leading)
        };

        hstack!(
            scroll(
                vstack!(title(), self.vehicle_card(bay), self.load_card(&items, &plan))
                    .spacing(14.0)
                    .alignment(HorizontalAlignment::Leading)
                    .padding_length(16.0),
            )
            .frame_width(380.0),
            vstack!(self.verdict(bay, &items, &plan), scene(), self.steps(&items, &plan, shown)).spacing(14.0).padding_length(16.0),
        )
        .spacing(0.0)
        .background_color(PAPER)
    }
}

/// The first view the app shows.
fn home() -> impl View {
    Planner::new()
}

#[bunny_ui::preview]
fn home_preview() -> impl View {
    home()
}

// `app!` defines `run` — what `main` calls — and, on the web, the export
// the page boots.
#[allow(deprecated)]
mod start {
    bunny_ui::app!(super::home, bunny_ui::AppConfig::new().size(1180.0, 760.0));
}

pub use start::run;
