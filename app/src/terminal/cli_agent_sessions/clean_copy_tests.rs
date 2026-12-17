use super::clean_copied_text;

#[test]
fn removes_bullet_margin_and_trailing_spaces() {
    assert_eq!(
        clean_copied_text(
            "● Olá Ana!  \n\n  Segue a proposta.   \n  Obrigado",
            80,
            false
        ),
        "Olá Ana!\n\nSegue a proposta.\nObrigado"
    );
}

#[test]
fn removes_quote_bars() {
    assert_eq!(
        clean_copied_text("  ▎ Olá Ana!\n  ▎\n  ▎ Até já", 80, false),
        "Olá Ana!\n\nAté já"
    );
}

#[test]
fn joins_lines_wrapped_at_the_pane_width() {
    assert_eq!(
        clean_copied_text("  um dois tres quatro\n  cinco seis\n  - sete", 24, false),
        "um dois tres quatro cinco seis\n- sete"
    );
}

#[test]
fn keeps_short_lines_lists_and_code_indentation() {
    let text = "Olá\nAna\n1. um\n2. dois\n    codigo";
    assert_eq!(clean_copied_text(text, 80, false), text);
}

#[test]
fn joins_only_marked_lines_when_the_program_marks_them() {
    assert_eq!(
        clean_copied_text("um dois\u{a0}\ntres\nquatro", 8, true),
        "um dois tres\nquatro"
    );
}

#[test]
fn selection_from_the_middle_of_a_row() {
    assert_eq!(
        clean_copied_text("fim da frase que\n  continua aqui.", 80, false),
        "fim da frase que continua aqui."
    );
    assert_eq!(clean_copied_text("   palavra", 80, false), "palavra");
    assert_eq!(clean_copied_text("", 80, false), "");
}
