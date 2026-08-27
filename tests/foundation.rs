use jxl_rust::*;

fn limits() -> ResourceLimits {
    ResourceLimits::default()
}

fn u8_plane(width: usize, height: usize) -> Plane<u8> {
    Plane::new(width, height, &limits()).expect("u8 plane")
}

#[test]
fn typed_planes_keep_storage_and_precision_separate() {
    let p = Plane::<u16>::new(2, 2, &limits()).expect("plane");
    assert_eq!(Plane::<u16>::storage(), SampleStorage::U16);
    let image = ImageBuffer::from_planes(
        ImageSpec {
            width: 2,
            height: 2,
            color_model: ColorModel::Gray,
            extra_channels: vec![],
            color: ColorInformation::default(),
            limits: limits(),
        },
        vec![OwnedPlane::u16(p, NativePrecision::Integer { bits: 16 }).expect("owned plane")],
    )
    .expect("image");
    assert_eq!(
        image.planes()[0].precision(),
        NativePrecision::Integer { bits: 16 }
    );
}

#[test]
fn mismatched_precision_is_rejected_without_conversion() {
    let p = Plane::<u16>::new(1, 1, &limits()).expect("plane");
    let result = ImageBuffer::from_planes(
        ImageSpec {
            width: 1,
            height: 1,
            color_model: ColorModel::Gray,
            extra_channels: vec![],
            color: ColorInformation::default(),
            limits: limits(),
        },
        vec![OwnedPlane::U16 {
            plane: p,
            precision: NativePrecision::Float { bits: 32 },
        }],
    );
    assert!(matches!(result, Err(Error::UnsupportedRepresentation(_))));
}

#[test]
fn invalid_stride_and_short_slice_are_rejected() {
    assert!(matches!(
        Plane::<u8>::with_stride(2, 1, 1, &limits()),
        Err(Error::InvalidPixelLayout(_))
    ));
    assert!(matches!(
        Plane::<u8>::from_samples(
            2,
            2,
            PlaneLayout {
                offset: 0,
                row_stride: 2,
            },
            vec![0; 2],
            &limits()
        ),
        Err(Error::InvalidPixelLayout(_))
    ));
}

#[test]
fn resource_limit_is_checked_before_allocation() {
    let mut restricted = limits();
    restricted.frame_decoded_bytes = Some(3);
    assert!(matches!(
        Plane::<u8>::new(2, 2, &restricted),
        Err(Error::ResourceLimit(ResourceLimit {
            kind: ResourceKind::FrameDecodedBytes,
            ..
        }))
    ));
}

#[test]
fn codec_entry_points_never_false_succeed() {
    assert!(matches!(
        decode_bytes(&[]),
        Err(Error::UnsupportedFeature(
            UnsupportedFeature::CodecNotImplemented
        ))
    ));
    assert!(matches!(
        parse_info(&[], &DecodeOptions::default()),
        Err(Error::UnsupportedFeature(
            UnsupportedFeature::CodecNotImplemented
        ))
    ));
    assert!(matches!(
        reconstruct_jpeg_bytes(&[], &DecodeOptions::default()),
        Err(Error::UnsupportedFeature(
            UnsupportedFeature::CodecNotImplemented
        ))
    ));
}

#[test]
fn option_conflict_is_explicit() {
    let options = EncodeOptions {
        distance: Setting::Value(1.0),
        quality: Setting::Value(90.0),
        ..Default::default()
    };
    assert!(matches!(
        options.validate(),
        Err(Error::InvalidParameter(_))
    ));
}

#[test]
fn direct_owned_plane_variant_is_revalidated() {
    let plane = Plane::<u16>::new(1, 1, &limits()).expect("plane");
    let result = ImageBuffer::from_planes(
        ImageSpec {
            width: 1,
            height: 1,
            color_model: ColorModel::Gray,
            extra_channels: vec![],
            color: ColorInformation::default(),
            limits: limits(),
        },
        vec![OwnedPlane::U16 {
            plane,
            precision: NativePrecision::Float { bits: 32 },
        }],
    );
    assert!(matches!(result, Err(Error::UnsupportedRepresentation(_))));
}

#[test]
fn float_alpha_and_icc_budget_are_checked() {
    let alpha = ExtraChannelInformation {
        role: ExtraChannelRole::Alpha,
        associated_color_channel_indices: vec![0],
        premultiplied: false,
    };
    let mut restricted = limits();
    restricted.icc_bytes = Some(0);
    let result = ImageBuffer::from_planes(
        ImageSpec {
            width: 1,
            height: 1,
            color_model: ColorModel::Gray,
            extra_channels: vec![alpha.clone()],
            color: ColorInformation::IccProfile(vec![1, 2]),
            limits: restricted,
        },
        vec![
            OwnedPlane::f32(
                Plane::<f32>::new(1, 1, &limits()).expect("core"),
                NativePrecision::Float { bits: 32 },
            )
            .expect("core plane"),
            OwnedPlane::F32 {
                plane: Plane::from_samples(
                    1,
                    1,
                    PlaneLayout {
                        offset: 0,
                        row_stride: 1,
                    },
                    vec![f32::NAN],
                    &limits(),
                )
                .expect("nan plane"),
                precision: NativePrecision::Float { bits: 32 },
            },
        ],
    );
    assert!(matches!(result, Err(Error::ResourceLimit(_))));

    let nan_result = ImageBuffer::from_planes(
        ImageSpec {
            width: 1,
            height: 1,
            color_model: ColorModel::Gray,
            extra_channels: vec![alpha],
            color: ColorInformation::default(),
            limits: limits(),
        },
        vec![
            OwnedPlane::u8(
                Plane::<u8>::new(1, 1, &limits()).expect("core"),
                NativePrecision::Integer { bits: 8 },
            )
            .expect("core plane"),
            OwnedPlane::F32 {
                plane: Plane::from_samples(
                    1,
                    1,
                    PlaneLayout {
                        offset: 0,
                        row_stride: 1,
                    },
                    vec![f32::NAN],
                    &limits(),
                )
                .expect("nan plane"),
                precision: NativePrecision::Float { bits: 32 },
            },
        ],
    );
    assert!(matches!(
        nan_result,
        Err(Error::UnsupportedRepresentation(_))
    ));
}

#[test]
fn sequence_entry_points_never_report_eof_before_implementation() {
    assert!(matches!(
        JxlSequenceDecoder::new(&[], DecodeOptions::default()),
        Err(Error::UnsupportedFeature(
            UnsupportedFeature::CodecNotImplemented
        ))
    ));
}

#[test]
fn mixed_core_planes_and_logical_extra_dimensions_are_supported() {
    let spec = ImageSpec {
        width: 2,
        height: 2,
        color_model: ColorModel::Rgb,
        extra_channels: vec![ExtraChannelInformation {
            role: ExtraChannelRole::SpotColor,
            associated_color_channel_indices: vec![0, 1, 2],
            premultiplied: false,
        }],
        color: ColorInformation::Cicp([1, 2, 3, 4]),
        limits: limits(),
    };
    let result = ImageBuffer::from_planes(
        spec,
        vec![
            OwnedPlane::u8(
                Plane::new(2, 2, &limits()).expect("r"),
                NativePrecision::Integer { bits: 8 },
            )
            .expect("r plane"),
            OwnedPlane::u16(
                Plane::new(2, 2, &limits()).expect("g"),
                NativePrecision::Integer { bits: 12 },
            )
            .expect("g plane"),
            OwnedPlane::f32(
                Plane::new(2, 2, &limits()).expect("b"),
                NativePrecision::Float { bits: 32 },
            )
            .expect("b plane"),
            OwnedPlane::u8(
                Plane::new(1, 1, &limits()).expect("spot"),
                NativePrecision::Integer { bits: 8 },
            )
            .expect("spot plane"),
        ],
    );
    assert!(result.is_ok());
}

#[test]
fn backing_byte_budget_counts_extra_plane_storage_not_canvas_area() {
    let mut bounded = limits();
    bounded.frame_decoded_bytes = Some(13);
    let spec = ImageSpec {
        width: 2,
        height: 2,
        color_model: ColorModel::Rgb,
        extra_channels: vec![ExtraChannelInformation {
            role: ExtraChannelRole::SpotColor,
            associated_color_channel_indices: vec![0, 1, 2],
            premultiplied: false,
        }],
        color: ColorInformation::default(),
        limits: bounded,
    };
    let planes = vec![
        OwnedPlane::u8(u8_plane(2, 2), NativePrecision::Integer { bits: 8 }).expect("r"),
        OwnedPlane::u8(u8_plane(2, 2), NativePrecision::Integer { bits: 8 }).expect("g"),
        OwnedPlane::u8(u8_plane(2, 2), NativePrecision::Integer { bits: 8 }).expect("b"),
        OwnedPlane::u8(u8_plane(1, 1), NativePrecision::Integer { bits: 8 }).expect("spot"),
    ];
    assert!(ImageBuffer::from_planes(spec.clone(), planes).is_ok());
    let mut too_small = spec;
    too_small.limits.frame_decoded_bytes = Some(12);
    let planes = vec![
        OwnedPlane::u8(u8_plane(2, 2), NativePrecision::Integer { bits: 8 }).expect("r"),
        OwnedPlane::u8(u8_plane(2, 2), NativePrecision::Integer { bits: 8 }).expect("g"),
        OwnedPlane::u8(u8_plane(2, 2), NativePrecision::Integer { bits: 8 }).expect("b"),
        OwnedPlane::u8(u8_plane(1, 1), NativePrecision::Integer { bits: 8 }).expect("spot"),
    ];
    assert!(matches!(
        ImageBuffer::from_planes(too_small, planes),
        Err(Error::ResourceLimit(_))
    ));
}

#[test]
fn meaningful_bits_alpha_associations_and_stride_overflow_are_rejected() {
    let too_wide = Plane::from_samples(
        1,
        1,
        PlaneLayout {
            offset: 0,
            row_stride: 1,
        },
        vec![4_u8],
        &limits(),
    )
    .expect("plane");
    let result = ImageBuffer::from_planes(
        ImageSpec {
            width: 1,
            height: 1,
            color_model: ColorModel::Gray,
            extra_channels: vec![],
            color: ColorInformation::default(),
            limits: limits(),
        },
        vec![OwnedPlane::U8 {
            plane: too_wide,
            precision: NativePrecision::Integer { bits: 2 },
        }],
    );
    assert!(matches!(result, Err(Error::UnsupportedRepresentation(_))));

    let alpha = ExtraChannelInformation {
        role: ExtraChannelRole::Alpha,
        associated_color_channel_indices: vec![0],
        premultiplied: false,
    };
    let result = ImageBuffer::from_planes(
        ImageSpec {
            width: 1,
            height: 1,
            color_model: ColorModel::Gray,
            extra_channels: vec![alpha],
            color: ColorInformation::default(),
            limits: limits(),
        },
        vec![
            OwnedPlane::u8(u8_plane(1, 1), NativePrecision::Integer { bits: 8 }).expect("gray"),
            OwnedPlane::F32 {
                plane: Plane::from_samples(
                    1,
                    1,
                    PlaneLayout {
                        offset: 0,
                        row_stride: 1,
                    },
                    vec![1.5],
                    &limits(),
                )
                .expect("alpha"),
                precision: NativePrecision::Float { bits: 32 },
            },
        ],
    );
    assert!(matches!(result, Err(Error::UnsupportedRepresentation(_))));

    let duplicate = ExtraChannelInformation {
        role: ExtraChannelRole::SpotColor,
        associated_color_channel_indices: vec![0, 0],
        premultiplied: false,
    };
    let result = ImageBuffer::from_planes(
        ImageSpec {
            width: 1,
            height: 1,
            color_model: ColorModel::Gray,
            extra_channels: vec![duplicate],
            color: ColorInformation::default(),
            limits: limits(),
        },
        vec![
            OwnedPlane::u8(u8_plane(1, 1), NativePrecision::Integer { bits: 8 }).expect("gray"),
            OwnedPlane::u8(u8_plane(1, 1), NativePrecision::Integer { bits: 8 }).expect("extra"),
        ],
    );
    assert!(matches!(result, Err(Error::InvalidPixelLayout(_))));
    assert!(matches!(
        Plane::<u8>::with_stride(usize::MAX, 2, usize::MAX, &limits()),
        Err(Error::SizeOverflow(_))
    ));
}

#[test]
fn peak_working_budget_includes_owned_icc_bytes() {
    let mut bounded = limits();
    bounded.peak_working_bytes = Some(2);
    let result = ImageBuffer::from_planes(
        ImageSpec {
            width: 1,
            height: 1,
            color_model: ColorModel::Gray,
            extra_channels: vec![],
            color: ColorInformation::IccProfile(vec![1, 2]),
            limits: bounded,
        },
        vec![OwnedPlane::u8(u8_plane(1, 1), NativePrecision::Integer { bits: 8 }).expect("gray")],
    );
    assert!(matches!(
        result,
        Err(Error::ResourceLimit(ResourceLimit {
            kind: ResourceKind::PeakWorkingBytes,
            ..
        }))
    ));
}
