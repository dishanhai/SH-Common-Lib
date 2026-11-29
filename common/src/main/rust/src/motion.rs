//! Closed-form motion calculations. Elapsed time and time constants use the same unit.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Response {
    pub value: f64,
    pub input: f64,
    /// Integral of `value` from the initial state to the sampled time.
    pub integral: f64,
}

/// Samples two cascaded first-order responses with the same time constant.
/// A negative elapsed time evaluates the same trajectory before its initial state.
///
/// # Panics
///
/// Panics if `time_constant` is non-positive or non-finite.
pub fn damped_response(
    value: f64,
    input: f64,
    target: f64,
    elapsed: f64,
    time_constant: f64,
) -> Response {
    assert!(time_constant.is_finite() && time_constant > 0.0);
    let z = elapsed / time_constant;
    let decay = (-z).exp();
    Response {
        value: target + (value - target + (input - target) * z) * decay,
        input: target + (input - target) * decay,
        integral: time_constant
            * (target * z - (value - target) * (-z).exp_m1()
                + (input - target) * (1.0 - (1.0 + z) * decay)),
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ErrorSample {
    pub error: f64,
    pub velocity: f64,
}

/// Samples critically damped decay towards zero using the initial error and velocity.
///
/// # Panics
///
/// Panics if `time_constant` is non-positive or non-finite.
pub fn settle_error(error: f64, velocity: f64, elapsed: f64, time_constant: f64) -> ErrorSample {
    assert!(time_constant.is_finite() && time_constant > 0.0);
    let slope = velocity + error / time_constant;
    let decay = (-elapsed / time_constant).exp();
    let error = error + elapsed * slope;
    ErrorSample {
        error: error * decay,
        velocity: (slope - error / time_constant) * decay,
    }
}
