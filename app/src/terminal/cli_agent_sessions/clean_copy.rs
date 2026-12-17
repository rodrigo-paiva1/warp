//! Optfy: cleans text copied from a CLI agent pane (Claude Code and similar) so that it can be
//! pasted into a message as is: no bullet, no left margin, no quote bar, no trailing spaces and
//! no line break where the agent merely wrapped a paragraph to the pane width.

use unicode_width::UnicodeWidthStr;

/// Marks, at the end of a line, that the program wrapped the paragraph there (it continues on
/// the next line). Written by the Optfy conversation viewer.
const WRAP_MARK: char = '\u{a0}';

/// How many columns before the pane edge an agent may already wrap.
const WRAP_SLACK: usize = 4;

fn is_list_item(line: &str) -> bool {
    let line = line.trim_start();
    if ["- ", "* ", "• ", "+ "]
        .iter()
        .any(|mark| line.starts_with(mark))
    {
        return true;
    }
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    digits > 0 && (line[digits..].starts_with(". ") || line[digits..].starts_with(") "))
}

fn has_box_drawing(line: &str) -> bool {
    line.chars().any(|c| ('\u{2500}'..='\u{257f}').contains(&c))
}

/// Cleans `text`, copied from a pane `columns` wide. When `program_marks_wraps` is set, only the
/// line breaks marked by the program are removed; otherwise they are inferred from the width.
pub fn clean_copied_text(text: &str, columns: usize, program_marks_wraps: bool) -> String {
    let originals: Vec<&str> = text.split('\n').collect();

    // Bullets count as margin.
    let mut lines: Vec<String> = originals
        .iter()
        .map(|line| {
            let line = line.trim_end();
            match line.strip_prefix('●').or_else(|| line.strip_prefix('⏺')) {
                Some(rest) if rest.starts_with(' ') => format!(" {rest}"),
                _ => line.to_owned(),
            }
        })
        .collect();

    // Remove the margin shared by all lines. The first one may have been selected from the
    // middle, so it only counts when it is the only one.
    let margin_of = |line: &String| line.chars().take_while(|c| *c == ' ').count();
    let margin = lines
        .iter()
        .skip(1)
        .filter(|line| !line.is_empty())
        .map(margin_of)
        .min()
        .unwrap_or(usize::MAX);
    for line in &mut lines {
        let remove = margin_of(line).min(margin);
        line.drain(..remove);
    }

    // Quote bars.
    for line in &mut lines {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed
            .strip_prefix('▎')
            .or_else(|| trimmed.strip_prefix('▌'))
        {
            *line = rest.strip_prefix(' ').unwrap_or(rest).to_owned();
        }
    }

    let mut result = String::with_capacity(text.len());
    for (index, line) in lines.iter().enumerate() {
        result.push_str(line);
        let Some(next) = lines.get(index + 1) else {
            break;
        };
        let continues = if program_marks_wraps {
            originals[index].trim_end_matches(' ').ends_with(WRAP_MARK) && !next.is_empty()
        } else {
            wraps_into(originals[index].trim_end(), index == 0, line, next, columns)
        };
        result.push(if continues { ' ' } else { '\n' });
    }
    result
}

/// Whether `line` was broken only because the first word of `next` did not fit in the pane.
fn wraps_into(original: &str, is_first: bool, line: &str, next: &str, columns: usize) -> bool {
    if line.is_empty()
        || next.is_empty()
        || next.starts_with(' ')
        || is_list_item(next)
        || has_box_drawing(line)
        || has_box_drawing(next)
    {
        return false;
    }
    let width = original.width();
    // Wider than the pane: the terminal wrapped it, so this is where the line really ends.
    if width > columns {
        return false;
    }
    let next_word = next.split(' ').next().unwrap_or_default().width();
    if width + 1 + next_word + WRAP_SLACK > columns {
        return true;
    }
    // The first line may start in the middle of a row, so its width says nothing.
    is_first
        && next.chars().next().is_some_and(char::is_lowercase)
        && !line.ends_with(['.', ':', '!', '?', ';'])
}

#[cfg(test)]
#[path = "clean_copy_tests.rs"]
mod tests;
