//! Enveloppe sûre autour de la bibliothèque C existante (`c/`).

unsafe extern "C" {
    /// Voir `c/somme.h`.
    fn hc_somme(data: *const u8, len: usize) -> u32;
}

/// Somme de contrôle d'une trame : addition des octets, modulo 2^32.
pub fn somme(data: &[u8]) -> u32 {
    // SAFETY: `data.as_ptr()` est lisible sur `data.len()` octets, et hc_somme ne fait que lire.
    unsafe { hc_somme(data.as_ptr(), data.len()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn somme_vide() {
        assert_eq!(somme(&[]), 0);
    }

    #[test]
    fn somme_simple() {
        assert_eq!(somme(&[1, 2, 3, 255]), 261);
    }

    #[test]
    fn somme_grande() {
        assert_eq!(somme(&[255; 300]), 76_500);
    }
}
