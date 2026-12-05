use super::*;

#[test]
fn each_role_has_its_style() {
    assert_eq!(style(Role::Dim).fg, Some(Color::DarkGray));
    assert_eq!(style(Role::Error).fg, Some(Color::Red));
    assert_eq!(style(Role::Warning).fg, Some(Color::Yellow));
    assert!(style(Role::Highlight).add_modifier.contains(Modifier::BOLD));
    assert_eq!(style(Role::Highlight).fg, Some(Color::Yellow));
    assert!(
        style(Role::Selected)
            .add_modifier
            .contains(Modifier::REVERSED)
    );
    assert_eq!(style(Role::Selected).fg, None);
}
