//! Quines còpies de seguretat es conserven.

use std::collections::BTreeSet;

use time::OffsetDateTime;

const DIES: usize = 7;
const SETMANES: usize = 4;
const MESOS: usize = 12;

/// Rep el moment de cada còpia, en segons, i torna el de les que sobren.
///
/// Es queda la darrera de cada un dels darrers dies, setmanes i mesos **que
/// tenen còpia**. Per això, si se'n deixen de fer, no en sobra cap més. Els dies
/// són en hora universal, i les setmanes comencen el dilluns.
pub fn copies_que_sobren(moments: &[i64]) -> Vec<i64> {
    let moments: BTreeSet<i64> = moments.iter().copied().collect();
    let mut dies = BTreeSet::new();
    let mut setmanes = BTreeSet::new();
    let mut mesos = BTreeSet::new();
    let mut sobren = Vec::new();
    for moment in moments.into_iter().rev() {
        // Si no se sap de quin dia és, no s'esborra.
        let Ok(quan) = OffsetDateTime::from_unix_timestamp(moment) else {
            continue;
        };
        let dia = quan.date();
        let (any, setmana, _) = dia.to_iso_week_date();
        // Totes tres s'han de mirar sempre: una còpia pot comptar per a més d'un grup.
        let es_queda = [
            primera(&mut dies, dia.to_julian_day(), DIES),
            primera(&mut setmanes, any * 100 + i32::from(setmana), SETMANES),
            primera(
                &mut mesos,
                dia.year() * 100 + i32::from(u8::from(dia.month())),
                MESOS,
            ),
        ];
        if !es_queda.contains(&true) {
            sobren.push(moment);
        }
    }
    sobren
}

/// Si és la primera d'aquest grup, i encara hi cap.
fn primera(vistos: &mut BTreeSet<i32>, grup: i32, maxim: usize) -> bool {
    vistos.len() < maxim && vistos.insert(grup)
}

#[cfg(test)]
mod proves {
    use proptest::prelude::*;

    use super::*;

    const DIA: i64 = 24 * 60 * 60;
    /// L'1 de gener de 2027 a migdia, que era divendres.
    const ANY_NOU: i64 = 1_798_804_800;

    #[test]
    fn amb_una_copia_cada_dia_queden_7_dies_4_setmanes_i_12_mesos() {
        let totes: Vec<i64> = (0..800).map(|i| ANY_NOU - i * DIA).collect();
        let sobren = copies_que_sobren(&totes);
        let queden: Vec<i64> = totes
            .iter()
            .filter(|m| !sobren.contains(m))
            .map(|m| (ANY_NOU - m) / DIA)
            .collect();
        // 7 dies; els diumenges 27, 20 i 13 (el 27 ja hi és); i cada fi de mes.
        assert_eq!(
            queden,
            [
                0, 1, 2, 3, 4, 5, 6, 12, 19, 32, 62, 93, 123, 154, 185, 215, 246, 276, 307
            ]
        );
    }

    #[test]
    fn d_un_mateix_dia_nomes_queda_la_darrera() {
        assert_eq!(copies_que_sobren(&[ANY_NOU, ANY_NOU + 60]), [ANY_NOU]);
    }

    proptest! {
        #[test]
        fn mai_no_sobra_la_mes_nova_ni_en_queden_massa(moments in prop::collection::vec(0..4_000_000_000_i64, 1..200)) {
            let uniques: BTreeSet<i64> = moments.iter().copied().collect();
            let sobren = copies_que_sobren(&moments);
            prop_assert!(!sobren.contains(uniques.last().unwrap()));
            prop_assert!(uniques.len() - sobren.len() <= DIES + SETMANES + MESOS);
            // Sense còpies noves, tornar-ho a mirar no n'esborra cap més.
            let queden: Vec<i64> = uniques.into_iter().filter(|m| !sobren.contains(m)).collect();
            prop_assert!(copies_que_sobren(&queden).is_empty());
        }
    }
}
