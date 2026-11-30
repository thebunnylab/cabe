//! The vehicles the page offers.
//!
//! A cargo bay is taken as a box: its inside length, width and height.
//! The two containers are the ISO 668 inside measures. The road vehicles
//! are round numbers for their class — makers and body builders differ
//! by a few centimetres, and a wheel arch takes its share — so the page
//! says so, and a visitor who knows the real bay types it ("Sob
//! medida").

use crate::pack::Bay;

pub struct Vehicle {
    pub name: &'static str,
    pub bay: Bay,
    /// What the page says under the measures.
    pub note: &'static str,
}

const ROUND: &str = "Medidas internas aproximadas da categoria. Confira as do seu veículo ou use Sob medida.";
const ISO: &str = "Medidas internas do padrão ISO 668.";

const fn bay(length: i32, width: i32, height: i32) -> Bay {
    Bay { length, width, height }
}

pub const VEHICLES: [Vehicle; 8] = [
    Vehicle { name: "Furgão pequeno (tipo Fiorino)", bay: bay(1850, 1300, 1300), note: ROUND },
    Vehicle { name: "Van furgão (tipo Master)", bay: bay(3100, 1750, 1850), note: ROUND },
    Vehicle { name: "Caminhonete baú (tipo HR)", bay: bay(2800, 1800, 1800), note: ROUND },
    Vehicle { name: "VUC baú", bay: bay(4300, 2100, 2100), note: ROUND },
    Vehicle { name: "Caminhão toco baú", bay: bay(7000, 2400, 2500), note: ROUND },
    Vehicle { name: "Carreta baú", bay: bay(14000, 2500, 2700), note: ROUND },
    Vehicle { name: "Contêiner 20 pés", bay: bay(5898, 2352, 2393), note: ISO },
    Vehicle { name: "Contêiner 40 pés", bay: bay(12032, 2352, 2393), note: ISO },
];
