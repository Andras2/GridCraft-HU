use gridcraft_formula::{FormulaLocale, parse, parse_input, print_input};

#[test]
fn hungarian_input_roundtrip() {
    let hu = FormulaLocale::Hu;
    for (local, canonical) in [
        ("SZUM(10;20)", "SUM(10,20)"),
        ("átlag(10;20)", "AVERAGE(10,20)"),
        ("KEREKÍTÉS(3,14159;2)", "ROUND(3.14159,2)"),
        ("HA(IGAZ;\"Árvíztűrő tükörfúrógép\";\"Nem\")", "IF(TRUE,\"Árvíztűrő tükörfúrógép\",\"Nem\")"),
        ("FKERES(1;A1:B3;2;HAMIS)", "VLOOKUP(1,A1:B3,2,FALSE)"),
        ("#ZÉRÓOSZTÓ!", "#DIV/0!"),
    ] {
        let expected = parse(canonical).unwrap();
        let actual = parse_input(local, hu, |_| false).unwrap();
        assert_eq!(actual, expected, "{local}");
        let displayed = print_input(&actual, hu, |_| false).unwrap();
        assert_eq!(parse_input(&displayed, hu, |_| false).unwrap(), expected);
    }
    assert_eq!(hu.function_name("SUM"), "SZUM");
    assert_eq!(hu.canonical_name("átlag"), "AVERAGE");
    assert_eq!(hu.list_separator(), ';');
    assert_eq!(hu.decimal_separator(), ',');
}

#[test]
fn hungarian_modern_aliases() {
    let hu = FormulaLocale::Hu;
    for (canonical, local) in [
        ("SORTBY", "RENDEZÉS.ALAP.SZERINT"), ("SEQUENCE", "SORSZÁMLISTA"),
        ("UNIQUE", "EGYEDI"), ("HSTACK", "VÍZSZ.HALMOZÁS"), ("VSTACK", "FÜGG.HALMOZÁS"),
    ] {
        assert_eq!(hu.function_name(canonical), local);
        assert_eq!(hu.canonical_name(local), canonical);
        let actual = parse_input(&format!("{local}(A1:A3)"), hu, |_| false).unwrap();
        assert_eq!(actual, parse(&format!("{canonical}(A1:A3)")).unwrap());
    }
    let mut names = std::collections::HashSet::new();
    for &(canonical, local) in hu.aliases() {
        assert!(names.insert(local.to_lowercase()), "duplicate Hungarian alias: {local}");
        assert_eq!(hu.canonical_name(local), canonical);
    }
}

#[test]
fn hungarian_audited_aliases() {
    let hu = FormulaLocale::Hu;
    for (canonical, local) in [
        ("CHOOSECOLS", "OSZLOPVÁLASZTÁS"),
        ("FINDB", "SZÖVEG.TALÁL2"),
        ("LEFTB", "BAL2"),
        ("LENB", "HOSSZ2"),
        ("MIDB", "KÖZÉP2"),
        ("RANDARRAY", "VÉLETLENTÖMB"),
        ("REPLACEB", "CSERE2"),
        ("RIGHTB", "JOBB2"),
        ("SEARCHB", "SZÖVEG.KERES2"),
    ] {
        assert_eq!(hu.function_name(canonical), local);
        assert_eq!(hu.canonical_name(local), canonical);
        let expected = parse(&format!("{canonical}(A1:A3)")).unwrap();
        let actual = parse_input(&format!("{local}(A1:A3)"), hu, |_| false).unwrap();
        assert_eq!(actual, expected, "{local}");
        let displayed = print_input(&actual, hu, |_| false).unwrap();
        assert_eq!(parse_input(&displayed, hu, |_| false).unwrap(), expected);
    }
}
