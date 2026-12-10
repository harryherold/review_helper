use std::rc::Rc;

use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::{
    model::{IdModel, SliceProxyModel},
    ui,
};

const BUFFER_COUNT: usize = 10;

#[macro_export]
macro_rules! cast_model {
    ($any_model:expr, $to_type:ty) => {
        $any_model.as_any().downcast_ref::<$to_type>().expect("[BUG] downcast_ref failed!")
    };
}

pub fn get_review_model(app_window: &ui::AppWindow, repository_id: usize) -> Option<ModelRc<ui::SlintReview>> {
    let repository_model = app_window.global::<ui::SlintReviewHelper>().get_repositories();
    let repository_model = cast_model!(repository_model, IdModel<ui::SlintRepository>);

    let repository = repository_model.get(repository_id)?;
    Some(repository.review_model)
}

pub fn get_slint_review(app_window: &ui::AppWindow, repository_id: usize, review_id: usize) -> Option<ui::SlintReview> {
    let review_model = get_review_model(app_window, repository_id)?;
    let review_model = cast_model!(review_model, IdModel<ui::SlintReview>);

    review_model.get(review_id)
}
pub fn get_note_model(app_window: &ui::AppWindow, repository_id: usize, review_id: usize) -> Option<ModelRc<ui::SlintNote>> {
    let review_model = get_review_model(app_window, repository_id)?;
    let review_model = cast_model!(review_model, IdModel<ui::SlintReview>);

    let review = review_model.get(review_id)?;
    Some(review.note_model)
}

pub fn get_file_diff_model(app_window: &ui::AppWindow, repository_id: usize, review_id: usize) -> Option<ModelRc<ui::SlintFileDiff>> {
    let review_model = get_review_model(app_window, repository_id)?;
    let review_model = cast_model!(review_model, IdModel<ui::SlintReview>);

    let review = review_model.get(review_id)?;
    Some(review.file_diff_model)
}

pub fn report_error(app_window: &ui::AppWindow, error: ui::SlintResult, detail_text: SharedString) {
    let model_rc = app_window.global::<ui::SlintErrors>().get_model();
    let model = cast_model!(model_rc, VecModel<ui::SlintErrorEntry>);
    model.push(ui::SlintErrorEntry {
        error_type: error,
        text: detail_text,
    });
    app_window.invoke_request_show_error();
}

fn partition_point(len: usize, mut before_bound: impl FnMut(usize) -> bool) -> usize {
    let (mut lo, mut hi) = (0, len);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if before_bound(mid) {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

// A note or a draft editor occupies one extra line-height directly after its code row.
pub fn diff_row_start(note_rows: &ModelRc<i32>, extra_edit_row: i32, row: usize) -> usize {
    let preceding_notes = partition_point(note_rows.row_count(), |i| {
        note_rows.row_data(i).is_some_and(|note_row| (note_row as usize) < row)
    });
    row + preceding_notes + usize::from(extra_edit_row >= 0 && (extra_edit_row as usize) < row)
}

pub fn update_diff_model(
    model: &SliceProxyModel<Rc<VecModel<ui::SlintDiffLine>>>,
    note_rows: &ModelRc<i32>,
    extra_edit_row: i32,
    line_height: f32,
    viewport_y: f32,
    available_height: f32,
) -> f32 {
    let row_count = model.source().row_count();
    let row_start = |row| diff_row_start(note_rows, extra_edit_row, row);
    let top = (viewport_y / line_height).floor() as usize;
    let bottom = ((viewport_y + available_height) / line_height).ceil() as usize;
    let first_visible = partition_point(row_count, |row| row_start(row) <= top).saturating_sub(1);
    let past_last_visible = partition_point(row_count, |row| row_start(row) < bottom);

    let start = first_visible.saturating_sub(BUFFER_COUNT);
    let end = (past_last_visible + BUFFER_COUNT).min(row_count);
    model.set_slice(start, end.saturating_sub(start));
    row_start(start) as f32 * line_height
}

pub fn set_diff_line_note(loaded_diffs: &IdModel<ui::SlintDiffLines>, file_id: usize, row: usize, note_id: i32) {
    let mut diff = loaded_diffs.get(file_id).unwrap_or_else(|| panic!("[BUG] Loaded diff {file_id} not found"));
    let mut line = diff.lines.row_data(row).unwrap_or_else(|| panic!("[BUG] Diff row {row} not found"));
    let has_note = line.note_id != -1;
    line.note_id = note_id;
    diff.lines.set_row_data(row, line);

    if has_note != (note_id != -1) {
        let mut note_rows: Vec<_> = diff.note_rows.iter().collect();
        match note_rows.binary_search(&(row as i32)) {
            Ok(index) => {
                note_rows.remove(index);
            }
            Err(index) => note_rows.insert(index, row as i32),
        }
        diff.note_rows = Rc::new(VecModel::from(note_rows)).into();
        loaded_diffs.update(file_id, diff);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffer_and_scroll_extent_include_notes_and_draft_editors() {
        let notes = ModelRc::from(Rc::new(VecModel::from(vec![0, 5, 98, 99])));
        let lines = Rc::new(VecModel::from_iter((0..100).map(|line_id| ui::SlintDiffLine { line_id, ..Default::default() })));
        let buffer = SliceProxyModel::new(lines);
        let line_height = 25.0;
        let viewport_height = 300.0;
        let edit = 20;
        let viewport_y = diff_row_start(&notes, edit, 100) as f32 * line_height - viewport_height;
        let target_y = diff_row_start(&notes, edit, 99) as f32 * line_height;
        assert_eq!(viewport_y, 2325.0);
        assert_eq!(target_y, 2575.0);
        assert!(target_y + line_height <= viewport_y + viewport_height);

        let start_y = update_diff_model(&buffer, &notes, edit, line_height, viewport_y, viewport_height);
        assert_eq!(start_y, 2075.0);
        assert_eq!(buffer.row_data(0).unwrap().line_id, 80);
        assert_eq!(buffer.iter().last().unwrap().line_id, 99);
    }

    #[test]
    fn updating_line_notes_keeps_the_sparse_index_sorted() {
        let model = IdModel::default();
        let lines = Rc::new(VecModel::from(vec![
            ui::SlintDiffLine {
                note_id: -1,
                ..Default::default()
            };
            3
        ]));
        model.add(
            0,
            ui::SlintDiffLines {
                lines: lines.into(),
                ..Default::default()
            },
        );
        set_diff_line_note(&model, 0, 2, 6);
        set_diff_line_note(&model, 0, 0, 7);
        set_diff_line_note(&model, 0, 2, 8);
        assert_eq!(model.get(0).unwrap().note_rows.iter().collect::<Vec<_>>(), vec![0, 2]);
        set_diff_line_note(&model, 0, 0, -1);
        assert_eq!(model.get(0).unwrap().note_rows.iter().collect::<Vec<_>>(), vec![2]);
    }
}
