//! The catalogue. Each file adds one area of the car.

pub mod body;
pub mod electrical;
pub mod engine;
pub mod leaper;
pub mod links;
pub mod running;
pub mod wiring;

/// Longitudinal datums, in mm from the front axle.
pub const REAR_AXLE: f32 = -2727.; // wheelbase 107.375 in
/// Height of the crankshaft centreline.
pub const CRANK_Y: f32 = 430.;
/// Wheel centre height with 6.40 x 15 tyres.
pub const HUB_Y: f32 = 330.;
/// Half tracks.
pub const FRONT_Z: f32 = 694.;
pub const REAR_Z: f32 = 640.;
/// Cylinder bore centres, number 6 at the front to number 1 at the rear.
pub const BORES: [f32; 6] = [150., 48., -54., -166., -268., -370.];
