// The entries of `by_hash::FOG_FIX`: data only, read by the code there (which says what
// an entry means); not part of the translator's identity (`crate::sources`): each
// program's cache key takes what applies to it (`crate::emit::rules_for`).
//
// Volumetric fog reconstruction history weights, adapted from JaxeMaster/Jaxe
// c21cedbc49 (itself adapted from sanleesam, skuza-oss/vodka#4018, 125e9ae2) under
// GPL-3.0-or-later. Only the history-weight half is ported here; packed tile coordinate
// handling is separate in this tree.
//
// One of four pixels is traced per frame. Tighten the history interval from two
// deviations to one in all six channels. Give an untraced pixel half the history
// weight so a beam moving off it leaves less of the old light.
{
    const NO_ALPHA: (usize, u64) = (16640, 0xf0be_87b0_bd37_d69e);
    const FULL: (usize, u64) = (18368, 0xdff4_546b_752d_2394);

    const fn edit((len, fnv): (usize, u64), from: usize, words: &'static [u32; 1]) -> Code {
        Code {
            len,
            fnv,
            from,
            to: from + 4,
            words,
            every_host: true,
        }
    }

    const NO_ALPHA_EDITS: &[Code] = &[
        edit(NO_ALPHA, 0x25c4, &[0x065C_3680]),
        edit(NO_ALPHA, 0x25c8, &[0x563C_36F2]),
        edit(NO_ALPHA, 0x25dc, &[0x5650_34F2]),
        edit(NO_ALPHA, 0x25f8, &[0x0652_3880]),
        edit(NO_ALPHA, 0x25fc, &[0x564C_38F2]),
        edit(NO_ALPHA, 0x261c, &[0x0652_3480]),
        edit(NO_ALPHA, 0x269c, &[0x0638_2A80]),
        edit(NO_ALPHA, 0x26a4, &[0x564E_2AF2]),
        edit(NO_ALPHA, 0x26ac, &[0x063A_2880]),
        edit(NO_ALPHA, 0x26bc, &[0x5654_28F2]),
        edit(NO_ALPHA, 0x26c8, &[0x0644_2C80]),
        edit(NO_ALPHA, 0x26d4, &[0x5656_2CF2]),
        edit(NO_ALPHA, 0x26f0, &[0x0002_34F0]),
    ];
    const FULL_EDITS: [Code; 13] = [
        edit(FULL, 0x2a24, &[0x0692_4480]),
        edit(FULL, 0x2a28, &[0x568C_44F2]),
        edit(FULL, 0x2a54, &[0x0692_4680]),
        edit(FULL, 0x2a60, &[0x568E_46F2]),
        edit(FULL, 0x2a74, &[0x0692_3C80]),
        edit(FULL, 0x2a90, &[0x5690_3CF2]),
        edit(FULL, 0x2af4, &[0x0686_3880]),
        edit(FULL, 0x2b00, &[0x5696_38F2]),
        edit(FULL, 0x2b04, &[0x0646_3480]),
        edit(FULL, 0x2b1c, &[0x0684_3680]),
        edit(FULL, 0x2b20, &[0x5694_36F2]),
        edit(FULL, 0x2b24, &[0x568A_34F2]),
        edit(FULL, 0x2b44, &[0x0002_3CF0]),
    ];

    // ReconstructRaymarch_High (e1a4af1d3785a7ab) and _Low (db967f7b25eba39a)
    // use the same registers and instructions as ClassifiedFull, 16 bytes later.
    // Neither reads the packed list. Only the history edits apply here.
    const HIGH: (usize, u64) = (FULL.0, 0x0bda_bdf7_e0bd_d6c6);
    const LOW: (usize, u64) = (FULL.0, 0x3bd6_7a16_c32e_dd22);

    const fn unclassified(fnv: u64) -> [Code; 13] {
        let mut edits = FULL_EDITS;
        let mut i = 0;
        while i < edits.len() {
            edits[i].fnv = fnv;
            edits[i].from += 16;
            edits[i].to += 16;
            i += 1;
        }
        edits
    }

    const HIGH_EDITS: &[Code] = &unclassified(HIGH.1);
    const LOW_EDITS: &[Code] = &unclassified(LOW.1);

    &[
        ("NO_ALPHA", NO_ALPHA.0, NO_ALPHA.1, NO_ALPHA_EDITS),
        ("FULL", FULL.0, FULL.1, &FULL_EDITS),
        ("HIGH", HIGH.0, HIGH.1, HIGH_EDITS),
        ("LOW", LOW.0, LOW.1, LOW_EDITS),
    ]
}
