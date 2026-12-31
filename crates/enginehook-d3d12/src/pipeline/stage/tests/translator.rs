use super::*;
use crate::pipeline::stage::own_rows::tests::give;

#[path = "../../../../../enginehook-decompiler/tests/common/empty.rs"]
mod empty;

const AMD: u32 = gpu_build::AMD_VENDOR;

#[test]
fn a_card_is_told_by_its_driver() {
    gpu_build::with_each_card(|kind| {
        let of = |radv| card(Some((AMD, false, 0, radv, false)));
        assert_eq!((of(false).driver, of(true).driver), (Driver::Amd, Driver::Radv));
        assert_eq!(card(Some((0, false, 0, true, false))).driver, Driver::Other);
        assert_eq!(card(None).driver, kind.driver.unwrap_or(Driver::Amd));
        // NVIDIA's cards have one lane count, Intel's 8 to 32.
        assert_eq!(of(false).lanes, kind.lanes.unwrap_or((32, 64)));
        assert_eq!(of(false).last_view, (kind.view_slots != u32::MAX).then_some(999_999));
        // Another maker's card is none of the column: no form of its driver.
        let intel = card(Some((0x8086, false, 0, false, false))).driver;
        assert_eq!(intel, if kind.driver == Some(Driver::Intel) { Driver::Intel } else { Driver::Other });
    });
}

/// The players' stores are kept under the identity of the code 3.2 had
/// (`build.rs`, `SAME_OUTPUT`): each kind of card asks the translator for the
/// same programs as its own program did.
#[test]
fn the_translator_is_told_what_3_2_told_it() {
    use crate::gpu_build::{AMD_AGS, AMD_PLAIN, NVIDIA};
    let told = |column, device| {
        let card = gpu_build::with_card(column, || card(Some(device)));
        (card.driver, card.lanes, card.fused_by_name, card.points_cut, card.last_view, card.savings == super::super::savings::savings(card.driver))
    };
    let amd = (Driver::Amd, (32, 64), true, false, None, true);
    assert_eq!(told(&AMD_AGS, (AMD, true, u32::MAX, false, false)), amd);
    assert_eq!(told(&AMD_PLAIN, (AMD, false, 0, false, false)), amd);
    assert_eq!(told(&AMD_PLAIN, (AMD, false, 0, true, false)), (Driver::Radv, (32, 64), true, false, None, true));
    assert_eq!(told(&NVIDIA, (0x10de, false, 0, false, false)), (Driver::Nvidia, (32, 32), false, false, Some(999_999), true));
}

#[test]
fn the_vendor_library_answers_for_the_fused_form() {
    gpu_build::with_each_card(|kind| {
        assert_eq!(card(Some((AMD, false, 0, false, false))).fused_by_name, !kind.ags);
        assert!(card(Some((AMD, true, u32::MAX, false, false))).fused_by_name);
        assert!(!card(Some((0, false, 0, false, false))).fused_by_name);
    });
}

/// NVIDIA's column knows it of its cards, so their stages have one key.
#[test]
fn the_device_answers_for_its_point_samplers() {
    gpu_build::with_each_card(|kind| {
        let of = |vendor, cuts| card(Some((vendor, false, 0, false, cuts))).points_cut;
        assert_eq!([of(AMD, false), of(AMD, true), of(0, true)], [false, true, true]);
        assert_eq!(of(0x10de, true), kind.driver != Some(Driver::Nvidia));
        assert!(!card(None).points_cut);
    });
}

#[test]
fn a_sampler_of_a_program_is_described_in_the_numbers_of_d3d12() {
    let sampler = Sampler {
        min: Filter::Linear,
        mag: Filter::Point,
        mip: Filter::Linear,
        anisotropy: 1,
        wrap: [Wrap::Clamp; 3],
        least_lod: 0x80,
        most_lod: 0x400,
        lod_bias: 0x180,
        fold: Fold::Average,
        test: Test::LessEqual,
        border: Border::OpaqueBlack,
        rounds: false,
    };
    let words = ImmediateSampler {
        filter: 0x11,
        address: [3; 3],
        mip_lod_bias: 1.5,
        max_anisotropy: 1,
        comparison: 4,
        border: 1,
        min_lod: 0.5,
        max_lod: 4.0,
    };
    assert_eq!(description(&sampler, false), words);
    assert_eq!(description(&sampler, true), ImmediateSampler { filter: 0x91, ..words });
}

#[test]
fn the_forms_of_a_create_reach_the_translator() {
    let masked = PixelForm { force_z_order: true, quad_mask: true, mask_early: true, mesh_limit: true, mask_row: Some(7) };
    let Form::Pixel(pixel) = form(ShaderStage::Pixel, masked) else { panic!() };
    // The force flag is the base form's.
    assert!(!pixel.forced_order && !pixel.linked);
    assert_eq!(pixel.quad_mask, Some(QuadMask { position_row: Some(7), keeps_early: true }));
    let forced = PixelForm { force_z_order: true, ..PixelForm::default() };
    let Form::Pixel(pixel) = form(ShaderStage::Pixel, forced) else { panic!() };
    assert!(pixel.forced_order && pixel.quad_mask.is_none());
    assert_eq!(form(ShaderStage::Mesh, masked), Form::Mesh(MeshForm { limited: true, linked: None }));
    assert_eq!(form(ShaderStage::Vertex, masked), Form::Plain);
}

#[test]
fn a_stop_has_the_name_and_the_reason() {
    let stopped = translate(b"no container", Form::Plain).unwrap_err();
    assert_eq!(stopped.name, "shader-read-container");
    assert!(!stopped.why.is_empty());
}

/// Without its correction a program is wrong and nothing would say so. The
/// digest is that of a program with one: the row asks for a form that an empty
/// program has not.
#[test]
fn every_shader_of_the_host_goes_through_the_corrections() {
    // Each once: a program may have a tuning beside its correction.
    let digests: std::collections::BTreeSet<_> = tuning::programs().map(|(_, digest)| digest).collect();
    let corrected: Vec<_> = digests.into_iter().map(empty::empty_compute).filter(|c| tuning::corrected(c).is_some()).collect();
    assert!(!corrected.is_empty());
    for container in corrected {
        let stopped = translate(&container, Form::Plain).unwrap_err();
        assert_eq!(stopped.name, "shader-row-container", "a row for it, and not the container of its line");
        give(&container, Some(1));
        let stopped = translate(&container, Form::Plain).unwrap_err();
        assert_eq!(stopped.name, "shader-repair");
        assert!(stopped.why.starts_with(tuning::corrected(&container).unwrap()), "{stopped}");
    }
    assert!(translate(&empty::empty_compute([0; 16]), Form::Plain).is_ok());
}
