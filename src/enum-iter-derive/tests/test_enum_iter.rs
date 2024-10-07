use enum_iter_derive::EnumIter;

#[test]
fn test_enum_iter() {
    #[derive(Debug, PartialEq, EnumIter)]
    enum Color {
        Red,
        Green,
        Blue,
    }

    let variants: Vec<Color> = Color::iter().collect();
    let expected = vec![Color::Red, Color::Green, Color::Blue];
    assert_eq!(variants, expected);
}

#[test]
fn test_enum_iter_display_name() {
    #[derive(Debug, PartialEq, EnumIter)]
    enum Color {
        Red,
        Green,
        Blue,
    }

    assert_eq!(Color::Red.display_name(), "Red");
    assert_eq!(Color::Green.display_name(), "Green");
    assert_eq!(Color::Blue.display_name(), "Blue");
}
