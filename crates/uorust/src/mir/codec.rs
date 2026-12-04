#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mathematical_word_codecs_require_exact_width_sb_34() {
        let widths = [(64, vec![])];
        for (source, native) in [(Ty::Integer(Some(128)), Ty::Signed(Some(128))), (Ty::Integer(None), Ty::Signed(None))] {
            let forward = scalar("input", &source, &native, &widths, &BTreeSet::new()).unwrap();
            assert!(!forward.valid.is_empty());
            assert!(scalar("input", &native, &source, &widths, &BTreeSet::new()).is_some());
        }
        assert!(scalar("input", &Ty::Integer(None), &Ty::Signed(None), &[(32, vec![]), (64, vec![])], &BTreeSet::new()).is_none());
        assert!(scalar("input", &Ty::Integer(Some(128)), &Ty::Signed(Some(64)), &widths, &BTreeSet::new()).is_none());
    }

    #[test]
    fn fixed_signed_word_boundaries_preserve_identity_sb_51_sb_53() {
        let widths = [(64, vec![])];
        for bits in [8, 16, 32, 64] {
            let source = Ty::Int(bits);
            let native = Ty::Signed(Some(bits));
            let forward = scalar("value", &source, &native, &widths, &BTreeSet::new()).unwrap();
            assert!(forward.value.contains("prim to_int value : Int"));
            let reverse = scalar("value", &native, &source, &widths, &BTreeSet::new()).unwrap();
            assert_eq!(reverse.declarations.len(), 1);
            assert!(crate::lex::render_decl(&reverse.declarations[0]).contains("prim bit_or"));
        }
        assert!(scalar("value", &Ty::Nat(Some(8)), &Ty::Signed(Some(8)), &widths, &BTreeSet::new()).is_none());
        assert!(scalar("value", &Ty::Signed(Some(8)), &Ty::Int(16), &widths, &BTreeSet::new()).is_none());
    }

    #[test]
    fn structural_carriers_preserve_container_kind_and_order_sb_54() {
        let a = Ty::Signed(Some(8));
        let b = Ty::Int(8);
        assert!(structural_pair(&Ty::List(Box::new(a.clone())), &Ty::List(Box::new(b.clone()))).is_some());
        assert!(structural_pair(&Ty::Set(Box::new(a.clone()), true), &Ty::Set(Box::new(b.clone()), false)).is_none());
        assert!(structural_pair(&Ty::Option(Box::new(a)), &Ty::List(Box::new(b))).is_none());
    }
}
