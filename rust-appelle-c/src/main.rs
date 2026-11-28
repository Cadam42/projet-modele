fn main() {
    let trame = [0x01u8, 0x02, 0x03, 0xFF];
    println!("somme de {trame:?} = {}", rust_appelle_c::somme(&trame));
}
