//! Batch scalar-bit equivalence, error isolation and length validation.
use ricemath_elliptic_modular::{
    Error,
    batch::{self, BatchError},
};

pub mod common;

type Scalar = fn(f64) -> Result<f64, Error>;
type Batch = fn(&[f64], &mut [f64]) -> Result<(), BatchError>;
fn calls() -> [(Scalar, Batch); 4] {
    [
        (ricemath_elliptic_modular::ellipk, batch::ellipk_batch),
        (ricemath_elliptic_modular::ellipe, batch::ellipe_batch),
        (ricemath_elliptic_modular::nome, batch::nome_batch),
        (
            ricemath_elliptic_modular::parameter_from_nome,
            batch::parameter_from_nome_batch,
        ),
    ]
}

#[test]
fn scalar_bits_at_all_lengths() {
    for (scalar, batch) in calls() {
        for len in [0, 1, 63, 64, 65, 200] {
            let input: Vec<_> = (0..len).map(|i| f64::from(i % 16) / 16.0).collect();
            let mut output = vec![-7.0; input.len()];
            assert_eq!(batch(&input, &mut output), Ok(()));
            for (&x, y) in input.iter().zip(output) {
                assert_eq!(y.to_bits(), scalar(x).unwrap().to_bits());
            }
        }
    }
}

#[test]
fn bad_elements_preserve_neighbors_and_first_error() {
    for (scalar, batch) in calls() {
        for bad in [f64::NAN, f64::INFINITY, 2.0] {
            for len in [1, 63, 64, 65, 200] {
                let mut input = vec![0.25; len];
                let index = len / 2;
                input[index] = bad;
                let mut output = vec![-7.0; len];
                assert_eq!(
                    batch(&input, &mut output),
                    Err(BatchError::Element {
                        index,
                        error: scalar(bad).unwrap_err(),
                    })
                );
                for (i, (&x, y)) in input.iter().zip(output).enumerate() {
                    if i == index {
                        assert!(y.is_nan());
                    } else {
                        assert_eq!(y.to_bits(), scalar(x).unwrap().to_bits());
                    }
                }
            }
        }
        let mut output = [0.0; 4];
        let input = [0.25, f64::NAN, 2.0, 0.5];
        assert_eq!(
            batch(&input, &mut output),
            Err(BatchError::Element {
                index: 1,
                error: scalar(f64::NAN).unwrap_err(),
            })
        );
        assert!(output[1].is_nan() && output[2].is_nan());
        assert_eq!(output[3].to_bits(), scalar(0.5).unwrap().to_bits());
    }
}

#[test]
fn length_errors_do_not_write() {
    for (_, batch) in calls() {
        for input_len in [0, 1, 63, 64, 65, 200] {
            for output_len in [0, 1, 63, 64, 65, 200, 201] {
                if input_len == output_len {
                    continue;
                }
                let mut output = vec![-7.0; output_len];
                assert_eq!(
                    batch(&vec![0.25; input_len], &mut output),
                    Err(BatchError::Length {
                        expected: input_len,
                        found: output_len
                    })
                );
                assert!(output.iter().all(|x| x.to_bits() == (-7.0_f64).to_bits()));
            }
        }
    }
}

#[test]
fn oracle_fixtures_through_singleton_batches() {
    for (name, (_, batch)) in ["ellipk", "ellipe", "nome", "parameter_from_nome"]
        .into_iter()
        .zip(calls())
    {
        let report = common::replay_real::<f64, _>(name, |x, _| {
            let mut output = [0.0];
            match batch(&[x], &mut output) {
                Ok(()) => Ok(output[0]),
                Err(BatchError::Element { error, .. }) => Err(error),
                Err(BatchError::Length { .. }) => panic!("singleton lengths agree"),
            }
        });
        assert!(report.rows > 0);
    }
}

/// Given scalar domain boundaries, batching preserves bits and the first scalar error.
#[test]
fn scalar_boundaries_preserve_bits_and_errors() {
    let input = [
        -0.0,
        0.0,
        f64::from_bits(1),
        f64::MIN_POSITIVE,
        f64::from_bits(1.0_f64.to_bits() - 1),
        1.0,
        -1.0,
        -f64::MAX,
    ];
    for (scalar, batch) in calls() {
        let mut output = [0.0; 8];
        let result = batch(&input, &mut output);
        let mut first = Ok(());
        for (index, (&x, y)) in input.iter().zip(output).enumerate() {
            match scalar(x) {
                Ok(value) => assert_eq!(y.to_bits(), value.to_bits()),
                Err(error) => {
                    assert!(y.is_nan());
                    if first.is_ok() {
                        first = Err(BatchError::Element { index, error });
                    }
                }
            }
        }
        assert_eq!(result, first);
    }
}
