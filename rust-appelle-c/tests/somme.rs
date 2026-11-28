// Tests d'intégration

#[test]
fn trame_de_reference() {
    assert_eq!(rust_appelle_c::somme(&[0x01, 0x02, 0x03, 0xFF]), 261);
}
