//! Allocation-free table calls, defined element by element by the scalar API.
//! Length errors leave the output unchanged. Element errors write NaN and processing
//! continues; the first error and its zero-based index are returned.

use crate::Error;

/// Failure of a table call.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BatchError {
    /// The output length differs from the input length; nothing was written.
    Length {
        /// Input length required for the output.
        expected: usize,
        /// Actual output length.
        found: usize,
    },
    /// The first scalar failure; every element has still been processed.
    Element {
        /// Zero-based failing element.
        index: usize,
        /// Unchanged error from the scalar function.
        error: Error,
    },
}

fn apply(
    input: &[f64],
    output: &mut [f64],
    scalar: fn(f64) -> Result<f64, Error>,
) -> Result<(), BatchError> {
    if input.len() != output.len() {
        return Err(BatchError::Length {
            expected: input.len(),
            found: output.len(),
        });
    }
    let mut first = None;
    for (index, (&x, y)) in input.iter().zip(output).enumerate() {
        *y = match scalar(x) {
            Ok(value) => value,
            Err(error) => {
                first.get_or_insert(BatchError::Element { index, error });
                f64::NAN
            }
        };
    }
    first.map_or(Ok(()), Err)
}

/// Evaluate [`crate::ellipk`] for a table of doubles. Use it to fill a table in one call.
///
/// # Usage
/// Pass equally sized input and caller-owned output slices. All elements are processed.
/// Successful values have exactly the scalar bits; scalar failures write NaN.
///
/// # Errors
/// Returns [`BatchError::Length`] before any writes for unequal lengths, or
/// [`BatchError::Element`] for the first scalar failure after filling the output.
///
/// # Examples
/// ```
/// use ricemath_elliptic_modular::batch::ellipk_batch;
/// let mut output = [0.0; 2];
/// ellipk_batch(&[0.0, 0.5], &mut output).unwrap();
/// ```
///
/// # See also
/// [`crate::ellipk`] defines the domain and computation.
/// Reading aid: [array programming](https://en.wikipedia.org/wiki/Array_programming).
///
/// # References
///
/// - Method: `docs/methods/batch.md#ellipk_batch`
pub fn ellipk_batch(input: &[f64], output: &mut [f64]) -> Result<(), BatchError> {
    apply(input, output, crate::ellipk)
}

/// Evaluate [`crate::ellipe`] for a table of doubles. Use it to fill a table in one call.
///
/// # Usage
/// Pass equally sized input and caller-owned output slices. All elements are processed.
/// Successful values have exactly the scalar bits; scalar failures write NaN.
///
/// # Errors
/// Returns [`BatchError::Length`] before any writes for unequal lengths, or
/// [`BatchError::Element`] for the first scalar failure after filling the output.
///
/// # Examples
/// ```
/// use ricemath_elliptic_modular::batch::ellipe_batch;
/// let mut output = [0.0; 2];
/// ellipe_batch(&[0.0, 0.5], &mut output).unwrap();
/// ```
///
/// # See also
/// [`crate::ellipe`] defines the domain and computation.
/// Reading aid: [array programming](https://en.wikipedia.org/wiki/Array_programming).
///
/// # References
///
/// - Method: `docs/methods/batch.md#ellipe_batch`
pub fn ellipe_batch(input: &[f64], output: &mut [f64]) -> Result<(), BatchError> {
    apply(input, output, crate::ellipe)
}

/// Evaluate [`fn@crate::nome`] for a table of doubles. Use it to fill a table in one call.
///
/// # Usage
/// Pass equally sized input and caller-owned output slices. All elements are processed.
/// Successful values have exactly the scalar bits; scalar failures write NaN.
///
/// # Errors
/// Returns [`BatchError::Length`] before any writes for unequal lengths, or
/// [`BatchError::Element`] for the first scalar failure after filling the output.
///
/// # Examples
/// ```
/// use ricemath_elliptic_modular::batch::nome_batch;
/// let mut output = [0.0; 2];
/// nome_batch(&[0.0, 0.5], &mut output).unwrap();
/// ```
///
/// # See also
/// [`fn@crate::nome`] defines the domain and computation.
/// Reading aid: [array programming](https://en.wikipedia.org/wiki/Array_programming).
///
/// # References
///
/// - Method: `docs/methods/batch.md#nome_batch`
pub fn nome_batch(input: &[f64], output: &mut [f64]) -> Result<(), BatchError> {
    apply(input, output, crate::nome)
}

/// Evaluate [`crate::parameter_from_nome`] for a table of doubles. Use it to fill a table in one call.
///
/// # Usage
/// Pass equally sized input and caller-owned output slices. All elements are processed.
/// Successful values have exactly the scalar bits; scalar failures write NaN.
///
/// # Errors
/// Returns [`BatchError::Length`] before any writes for unequal lengths, or
/// [`BatchError::Element`] for the first scalar failure after filling the output.
///
/// # Examples
/// ```
/// use ricemath_elliptic_modular::batch::parameter_from_nome_batch;
/// let mut output = [0.0; 2];
/// parameter_from_nome_batch(&[0.0, 0.5], &mut output).unwrap();
/// ```
///
/// # See also
/// [`crate::parameter_from_nome`] defines the domain and computation.
/// Reading aid: [array programming](https://en.wikipedia.org/wiki/Array_programming).
///
/// # References
///
/// - Method: `docs/methods/batch.md#parameter_from_nome_batch`
pub fn parameter_from_nome_batch(input: &[f64], output: &mut [f64]) -> Result<(), BatchError> {
    apply(input, output, crate::parameter_from_nome)
}
