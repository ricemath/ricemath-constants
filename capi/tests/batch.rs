//! C batch exports preserve scalar bits and isolate invalid identifiers and years.
use core::ptr::{null, null_mut};
use ricemath_constants::Constant;
use ricemath_constants_capi::*;

type Batch =
    extern "C" fn(*const u32, usize, *mut f64, usize, *mut usize, *mut rm_constants_detail) -> i32;
type Scalar = extern "C" fn(u32, *mut f64, *mut rm_constants_detail) -> i32;

#[test]
fn scalar_bits_and_invalid_indexes() {
    let calls: [(Batch, Scalar); 3] = [
        (rm_constants_value_batch, rm_constants_value),
        (rm_constants_uncertainty_batch, rm_constants_uncertainty),
        (
            rm_constants_relative_uncertainty_batch,
            rm_constants_relative_uncertainty,
        ),
    ];
    for (batch, scalar) in calls {
        for n in [0, 1, 63, 64, 65, 200] {
            let c: Vec<_> = Constant::ALL
                .iter()
                .copied()
                .cycle()
                .take(n)
                .map(|c| c as u32)
                .collect();
            let mut out = vec![f64::INFINITY; n];
            let mut failed = 0;
            assert_eq!(
                batch(
                    c.as_ptr(),
                    n,
                    out.as_mut_ptr(),
                    n,
                    &raw mut failed,
                    null_mut()
                ),
                0
            );
            assert_eq!(failed, usize::MAX);
            for (&c, &got) in c.iter().zip(&out) {
                let mut expected = f64::NAN;
                assert_eq!(scalar(c, &raw mut expected, null_mut()), 0);
                assert_eq!(got.to_bits(), expected.to_bits());
            }
            if n > 0 {
                let mut c = c;
                c[n / 2] = u32::MAX;
                assert_eq!(
                    batch(
                        c.as_ptr(),
                        n,
                        out.as_mut_ptr(),
                        n,
                        &raw mut failed,
                        null_mut()
                    ),
                    RM_CONSTANTS_INVALID_INPUT
                );
                assert_eq!(failed, n / 2);
                for (i, &got) in out.iter().enumerate() {
                    assert_eq!(got.is_nan(), i == n / 2);
                }
            }
        }
    }
}

#[test]
fn lengths_and_pointers() {
    for batch in [
        rm_constants_value_batch,
        rm_constants_uncertainty_batch,
        rm_constants_relative_uncertainty_batch,
    ] {
        let mut failed = 42;
        let mut out = [f64::INFINITY];
        let c = [Constant::Planck as u32];
        assert_eq!(
            batch(
                c.as_ptr(),
                1,
                out.as_mut_ptr(),
                0,
                &raw mut failed,
                null_mut()
            ),
            RM_CONSTANTS_LENGTH
        );
        assert_eq!(failed, 42);
        assert!(out[0].is_infinite());
        assert_eq!(
            batch(
                c.as_ptr(),
                1,
                out.as_mut_ptr(),
                2,
                &raw mut failed,
                null_mut()
            ),
            RM_CONSTANTS_LENGTH
        );
        assert_eq!(
            batch(null(), 0, null_mut(), 0, &raw mut failed, null_mut()),
            0
        );
        assert_eq!(
            batch(null(), 1, out.as_mut_ptr(), 1, &raw mut failed, null_mut()),
            RM_CONSTANTS_NULL_POINTER
        );
        assert_eq!(
            batch(c.as_ptr(), 1, null_mut(), 1, &raw mut failed, null_mut()),
            RM_CONSTANTS_NULL_POINTER
        );
        assert_eq!(
            batch(c.as_ptr(), 1, out.as_mut_ptr(), 1, null_mut(), null_mut()),
            RM_CONSTANTS_NULL_POINTER
        );
    }
}

#[test]
fn adjustment_calls_and_first_error_detail() {
    for n in [0, 1, 63, 64, 65, 200] {
        let c = vec![Constant::FineStructureConstant as u32; n];
        let from = vec![ricemath_constants::years()[0]; n];
        let to = vec![ricemath_constants::codata_year(); n];
        let mut out = vec![f64::NAN; n];
        let mut failed = 0;
        assert_eq!(
            rm_constants_value_in_batch(
                c.as_ptr(),
                n,
                to.as_ptr(),
                out.as_mut_ptr(),
                n,
                &raw mut failed,
                null_mut()
            ),
            0
        );
        for &got in &out {
            let mut expected = f64::NAN;
            assert_eq!(
                rm_constants_value_in(
                    Constant::FineStructureConstant as u32,
                    ricemath_constants::codata_year(),
                    &raw mut expected,
                    null_mut()
                ),
                0
            );
            assert_eq!(got.to_bits(), expected.to_bits());
        }
        assert_eq!(
            rm_constants_change_in_sigma_batch(
                c.as_ptr(),
                n,
                from.as_ptr(),
                to.as_ptr(),
                out.as_mut_ptr(),
                n,
                &raw mut failed,
                null_mut()
            ),
            0
        );
        for &got in &out {
            let expected = ricemath_constants::change_in_sigma(
                Constant::FineStructureConstant,
                ricemath_constants::years()[0],
                ricemath_constants::codata_year(),
            )
            .unwrap();
            assert_eq!(got.to_bits(), expected.to_bits());
        }
    }
}

#[test]
fn first_error_detail_and_adjustment_lengths() {
    let c = [Constant::FineStructureConstant as u32; 3];
    let y = [0, u16::MAX, ricemath_constants::codata_year()];
    let from = [ricemath_constants::years()[0]; 3];
    let mut out = [f64::INFINITY; 3];
    let mut failed = usize::MAX;
    let mut detail = rm_constants_detail {
        kind: 0,
        argument: [0; ARGUMENT_SIZE],
        reason: [0; REASON_SIZE],
    };
    assert_eq!(
        rm_constants_value_in_batch(
            c.as_ptr(),
            3,
            y.as_ptr(),
            out.as_mut_ptr(),
            3,
            &raw mut failed,
            &raw mut detail
        ),
        RM_CONSTANTS_INVALID_INPUT
    );
    assert_eq!(failed, 0);
    assert!(out[0].is_nan() && out[1].is_nan() && out[2].is_finite());
    assert_eq!(detail.argument[0], core::ffi::c_char::from_ne_bytes(*b"y"));
    assert_eq!(
        rm_constants_change_in_sigma_batch(
            c.as_ptr(),
            3,
            from.as_ptr(),
            y.as_ptr(),
            out.as_mut_ptr(),
            3,
            &raw mut failed,
            &raw mut detail
        ),
        RM_CONSTANTS_INVALID_INPUT
    );
    assert_eq!(failed, 0);
    assert_eq!(detail.argument[0], core::ffi::c_char::from_ne_bytes(*b"t"));
    for n in [0, 2, 4] {
        out.fill(f64::INFINITY);
        assert_eq!(
            rm_constants_value_in_batch(
                c.as_ptr(),
                3,
                y.as_ptr(),
                out.as_mut_ptr(),
                n,
                &raw mut failed,
                null_mut()
            ),
            RM_CONSTANTS_LENGTH
        );
        assert_eq!(
            rm_constants_change_in_sigma_batch(
                c.as_ptr(),
                3,
                from.as_ptr(),
                y.as_ptr(),
                out.as_mut_ptr(),
                n,
                &raw mut failed,
                null_mut()
            ),
            RM_CONSTANTS_LENGTH
        );
        assert!(out.iter().all(|v| v.is_infinite()));
    }
}

#[test]
fn python_batch_buffers() {
    if std::env::var_os("RICEMATH_REPO_TESTS").is_none() {
        return;
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let library = root.join("target/debug/libricemath_constants_capi.so");
    let output = std::process::Command::new("python3")
        .args([
            "-m",
            "unittest",
            "discover",
            "-s",
            "python/tests",
            "-p",
            "test_batch.py",
        ])
        .current_dir(root)
        .env("PYTHONPATH", "python")
        .env("PYRMATHCONSTANTS_LIB", library)
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
