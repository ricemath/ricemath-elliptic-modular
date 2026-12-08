use ricemath_elliptic_modular::parameter_from_nome;
#[test]
fn dump() {
    for i in 1..=900_u16 {
        let q = f32::from(i) / 1000.0;
        let got = parameter_from_nome(q).unwrap();
        let wide = parameter_from_nome(f64::from(q)).unwrap() as f32;
        println!("{q} {} {}", got.to_bits() as i64 - wide.to_bits() as i64, got);
    }
}
