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
