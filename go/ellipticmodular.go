package ellipticmodular

// Version is the version shared with the Rust crate.
const Version = "0.1.1"

// Float is a floating-point type supported by the functions.
type Float interface{ ~float32 | ~float64 }
