//! The 5 terrain physical simulation models for Footsteppr.

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::unreadable_literal,
    clippy::similar_names,
    clippy::too_many_lines
)]

use alloc::vec::Vec;

use crate::core::Prng;
use crate::footstep::dsp::{
    pd_add, pd_bp, pd_c, pd_clip, pd_div, pd_hip, pd_lop, pd_mul, pd_noise, pd_osc, pd_polyadd,
    pd_sqrt, pd_vcf,
};
use crate::footstep::sound::Terrain;

/// Generate terrain texture signal for a given `envelope_signal` using `rng`.
#[must_use]
pub fn generate_terrain_texture(
    terrain: Terrain,
    envelope_signal: &[f32],
    rng: &mut Prng,
    sample_rate: f32,
) -> Vec<f32> {
    match terrain {
        Terrain::Snow => generate_snow(envelope_signal, rng, sample_rate),
        Terrain::Grass => generate_grass(envelope_signal, rng, sample_rate),
        Terrain::Dirt => generate_dirt(envelope_signal, rng, sample_rate),
        Terrain::Gravel => generate_gravel(envelope_signal, rng, sample_rate),
        Terrain::Wood => generate_wood(envelope_signal, rng, sample_rate),
    }
}

fn generate_dirt(envelope_signal: &[f32], rng: &mut Prng, sample_rate: f32) -> Vec<f32> {
    let len = envelope_signal.len();
    let s_32 = pd_noise(rng, len);
    let s_31 = pd_lop(&s_32, &pd_c(80.0, len), sample_rate);
    let s_30 = pd_mul(&s_31, &pd_c(70.0, len));
    let s_29 = envelope_signal;
    let s_28 = pd_add(s_29, &pd_c(0.3, len));
    let s_27 = pd_mul(&s_28, &s_30);
    let s_26 = pd_mul(&s_27, &pd_c(70.0, len));
    let s_25 = pd_add(&s_26, &pd_c(70.0, len));
    let s_24 = pd_osc(&s_25, sample_rate);
    let s_23 = pd_hip(&s_24, &pd_c(200.0, len), sample_rate);
    let s_22 = pd_clip(&s_23, &pd_c(-1.0, len), &pd_c(1.0, len));
    let s_21 = pd_mul(&s_22, &pd_c(0.04, len));
    let s_18 = pd_mul(s_29, s_29);
    let s_14 = pd_mul(&s_18, &s_18);
    let s_6 = pd_mul(&s_14, &pd_c(500.0, len));
    let s_5 = pd_add(&s_6, &pd_c(40.0, len));
    let s_4 = pd_osc(&s_5, sample_rate);
    let s_3 = pd_mul(&s_4, &s_14);
    let s_2 = pd_mul(&s_3, &pd_c(0.5, len));
    pd_add(&s_2, &s_21)
}

fn generate_grass(envelope_signal: &[f32], rng: &mut Prng, sample_rate: f32) -> Vec<f32> {
    let len = envelope_signal.len();
    let s_60 = pd_noise(rng, len);
    let s_59 = pd_lop(&s_60, &pd_c(16.0, len), sample_rate);
    let s_58 = pd_mul(&s_59, &pd_c(23800.0, len));
    let s_57 = pd_add(&s_58, &pd_c(3400.0, len));
    let s_56 = pd_clip(&s_57, &pd_c(2000.0, len), &pd_c(10000.0, len));
    let s_54 = pd_lop(&s_60, &pd_c(2000.0, len), sample_rate);
    let s_52 = pd_lop(&s_60, &pd_c(300.0, len), sample_rate);
    let s_51 = pd_div(&s_52, &s_54);
    let s_50 = pd_hip(&s_51, &pd_c(2500.0, len), sample_rate);
    let s_43 = pd_mul(&s_50, &s_50);
    let s_29 = pd_mul(&s_43, &s_43);
    let s_28 = pd_mul(&s_29, &pd_c(1e-05, len));
    let s_27 = pd_clip(&s_28, &pd_c(-0.9, len), &pd_c(0.9, len));
    let s_26 = pd_vcf(&s_27, &s_56, &pd_c(1.0, len), sample_rate);
    let s_25 = pd_hip(&s_26, &pd_c(900.0, len), sample_rate);
    let s_24 = pd_mul(&s_25, &pd_c(0.3, len));
    let s_23 = envelope_signal;
    let s_22 = pd_mul(s_23, &s_24);
    let s_19 = pd_mul(s_23, s_23);
    let s_15 = pd_mul(&s_19, &s_19);
    let s_7 = pd_mul(&s_15, &pd_c(600.0, len));
    let s_6 = pd_add(&s_7, &pd_c(30.0, len));
    let s_5 = pd_osc(&s_6, sample_rate);
    let s_4 = pd_clip(&s_5, &pd_c(0.0, len), &pd_c(0.5, len));
    let s_3 = pd_mul(&s_4, &s_15);
    let s_2 = pd_mul(&s_3, &pd_c(0.8, len));
    pd_add(&s_2, &s_22)
}

fn generate_gravel(envelope_signal: &[f32], rng: &mut Prng, sample_rate: f32) -> Vec<f32> {
    let len = envelope_signal.len();
    let s_27 = envelope_signal;
    let s_26 = pd_mul(s_27, &pd_c(1000.0, len));
    let s_25 = pd_noise(rng, len);
    let s_24 = pd_lop(&s_25, &pd_c(50.0, len), sample_rate);
    let s_23 = pd_mul(&s_24, &pd_c(50000.0, len));
    let s_22 = pd_add(&s_23, &s_26);
    let s_21 = pd_clip(&s_22, &pd_c(500.0, len), &pd_c(10000.0, len));
    let s_19 = pd_lop(&s_25, &pd_c(2000.0, len), sample_rate);
    let s_17 = pd_lop(&s_25, &pd_c(300.0, len), sample_rate);
    let s_16 = pd_div(&s_17, &s_19);
    let s_15 = pd_hip(&s_16, &pd_c(400.0, len), sample_rate);
    let s_8 = pd_mul(&s_15, &s_15);
    let s_7 = pd_mul(&s_8, &pd_c(0.01, len));
    let s_6 = pd_clip(&s_7, &pd_c(-0.9, len), &pd_c(0.9, len));
    let s_5 = pd_vcf(&s_6, &s_21, &pd_c(3.0, len), sample_rate);
    let s_4 = pd_hip(&s_5, &pd_c(200.0, len), sample_rate);
    let s_3 = pd_mul(&s_4, &pd_c(2.0, len));
    pd_mul(s_27, &s_3)
}

fn generate_snow(envelope_signal: &[f32], rng: &mut Prng, sample_rate: f32) -> Vec<f32> {
    let len = envelope_signal.len();
    let s_29 = envelope_signal;
    let s_27 = pd_mul(s_29, &pd_c(9000.0, len));
    let s_26 = pd_add(&s_27, &pd_c(700.0, len));
    let s_25 = pd_noise(rng, len);
    let s_24 = pd_lop(&s_25, &pd_c(10.0, len), sample_rate);
    let s_23 = pd_mul(&s_24, &pd_c(17.0, len));
    let s_19 = pd_mul(&s_23, &s_23);
    let s_18 = pd_add(&s_19, &pd_c(0.5, len));
    let s_16 = pd_lop(&s_25, &pd_c(70.0, len), sample_rate);
    let s_14 = pd_lop(&s_25, &pd_c(50.0, len), sample_rate);
    let s_13 = pd_div(&s_14, &s_16);
    let s_12 = pd_noise(rng, len);
    let s_11 = pd_lop(&s_12, &pd_c(900.0, len), sample_rate);
    let s_9 = pd_lop(&s_12, &pd_c(110.0, len), sample_rate);
    let s_8 = pd_div(&s_9, &s_11);
    let s_7 = pd_mul(&s_8, &s_13);
    let s_6 = pd_mul(&s_7, &s_18);
    let s_5 = pd_clip(&s_6, &pd_c(-1.0, len), &pd_c(1.0, len));
    let s_4 = pd_hip(&s_5, &pd_c(300.0, len), sample_rate);
    let s_3 = pd_vcf(&s_4, &s_26, &pd_c(0.5, len), sample_rate);
    let s_2 = pd_mul(&s_3, s_29);
    pd_mul(&s_2, &pd_c(0.2, len))
}

fn generate_wood(envelope_signal: &[f32], rng: &mut Prng, sample_rate: f32) -> Vec<f32> {
    let len = envelope_signal.len();
    let s_29 = pd_noise(rng, len);
    let s_28 = pd_bp(&s_29, &pd_c(201.0, len), &pd_c(70.0, len), sample_rate);
    let s_26 = pd_bp(&s_29, &pd_c(189.0, len), &pd_c(90.0, len), sample_rate);
    let s_24 = pd_bp(&s_29, &pd_c(156.0, len), &pd_c(90.0, len), sample_rate);
    let s_22 = pd_bp(&s_29, &pd_c(123.0, len), &pd_c(20.0, len), sample_rate);
    let s_21 = pd_mul(&pd_polyadd(&[&s_22, &s_24, &s_26, &s_28]), &pd_c(8.0, len));
    let s_20 = envelope_signal;
    let s_18 = pd_mul(s_20, s_20);
    let s_17 = pd_mul(&s_18, &pd_c(2.0, len));
    let s_16 = pd_mul(&s_17, &s_21);
    let s_15 = pd_mul(&s_16, &pd_c(0.6, len));
    let s_14 = pd_noise(rng, len);
    let s_13 = pd_bp(&s_14, &pd_c(154.0, len), &pd_c(90.0, len), sample_rate);
    let s_11 = pd_bp(&s_14, &pd_c(139.0, len), &pd_c(90.0, len), sample_rate);
    let s_9 = pd_bp(&s_14, &pd_c(134.0, len), &pd_c(90.0, len), sample_rate);
    let s_7 = pd_bp(&s_14, &pd_c(95.0, len), &pd_c(90.0, len), sample_rate);
    let s_6 = pd_mul(&pd_polyadd(&[&s_7, &s_9, &s_11, &s_13]), &pd_c(6.0, len));
    let s_4 = pd_sqrt(s_20);
    let s_3 = pd_mul(&s_4, &s_6);
    let s_2 = pd_mul(&s_3, &pd_c(0.5, len));
    pd_add(&s_2, &s_15)
}
