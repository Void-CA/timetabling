use super::parse_rows;

#[test]
fn parsea_csv_con_comillas_y_tsv_con_tabs() {
    let rows = parse_rows("id,name\n\"a,1\",\"Mate \"\"I\"\"\"\n", ',').unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1].1[0], "a,1");
    assert_eq!(rows[1].1[1], "Mate \"I\"");

    let tsv = parse_rows("id\tname\na\tAula 1\n", '\t').unwrap();
    assert_eq!(tsv.len(), 2);
    assert_eq!(tsv[1].1[1], "Aula 1");
}
