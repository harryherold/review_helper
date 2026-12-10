use std::{cell::Cell, rc::Rc, time::Duration};

use slint::{
    ComponentHandle, Model, ModelRc, PlatformError, VecModel,
    platform::{
        self, Platform, WindowAdapter,
        software_renderer::{MinimalSoftwareWindow, RepaintBufferType},
    },
};

use crate::model::model_utils::diff_row_start;

slint::slint! {
    import { FileDiffWidget } from "../../ui/file_diff_widget.slint";
    import { SlintDiffLine, SlintDiffLines, SlintFileDiffCallbacks } from "../../ui/globals.slint";
    export { SlintDiffLine, SlintDiffLines, SlintFileDiffCallbacks }

    export component ScrollTestWindow inherits Window {
        width: 800px;
        height: 300px;
        in property <int> review_id;
        in-out property <int> file_id;

        public function select_file(id: int) {
            widget.prepare_file_change();
            root.file_id = id;
        }

        public function jump(row: int) {
            widget.scroll_to_line(widget.file_diff_id_parameter, row);
        }

        widget := FileDiffWidget {
            x: 0px;
            y: 0px;
            width: parent.width;
            height: parent.height;
            diff_model_index: root.file_id;
            file_diff_id_parameter: {
                review_id_parameters: { repository_id: 0, review_id: root.review_id },
                file_diff_id: root.file_id,
            };
        }
    }
}

struct TestPlatform(Rc<Cell<Duration>>);

impl Platform for TestPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer))
    }

    fn duration_since_start(&self) -> Duration {
        self.0.get()
    }
}

fn diff_lines(notes: Vec<i32>, scroll_position: f32) -> SlintDiffLines {
    let lines = (0..100).map(|row| SlintDiffLine {
        line_id: row,
        note_id: if notes.contains(&row) { row } else { -1 },
        ..Default::default()
    });
    SlintDiffLines {
        lines: Rc::new(VecModel::from_iter(lines)).into(),
        note_rows: Rc::new(VecModel::from(notes)).into(),
        scroll_position,
        ..Default::default()
    }
}

#[test]
fn scrolls_to_noted_rows_and_restores_only_the_matching_file() {
    let time = Rc::new(Cell::new(Duration::ZERO));
    platform::set_platform(Box::new(TestPlatform(time.clone()))).unwrap();
    let window = ScrollTestWindow::new().unwrap();
    let reviews = Rc::new(
        [
            VecModel::from(vec![diff_lines(vec![98, 99], 0.0), diff_lines(vec![], 0.0)]),
            VecModel::from(vec![SlintDiffLines::default()]),
            VecModel::from(vec![diff_lines(vec![], 75.0)]),
        ]
        .map(Rc::new),
    );
    let callbacks = window.global::<SlintFileDiffCallbacks>();
    callbacks.on_loaded_file_diffs_model({
        let reviews = reviews.clone();
        move |ids| ModelRc::from(reviews[ids.review_id as usize].clone())
    });
    callbacks.on_diff_row_start(|rows, edit, row| diff_row_start(&rows, edit, row as usize) as i32);

    // Substitute the controller's storage for the supplied test models.
    let last_viewport = Rc::new(Cell::new(None));
    callbacks.on_request_update_diff_model({
        let last_viewport = last_viewport.clone();
        let reviews = reviews.clone();
        move |ids, offset, _, _| {
            last_viewport.set(Some((ids.review_id_parameters.review_id, ids.file_diff_id, offset)));
            let files = &reviews[ids.review_id_parameters.review_id as usize];
            let index = ids.file_diff_id as usize;
            let mut diff = files.row_data(index).unwrap();
            if diff.scroll_position != offset {
                diff.scroll_position = offset;
                files.set_row_data(index, diff);
            }
            0.0
        }
    });

    window.show().unwrap();
    let tick = || {
        for _ in 0..4 {
            time.set(time.get() + Duration::from_millis(32));
            platform::update_timers_and_animations();
        }
    };
    tick();
    window.invoke_jump(99);
    // 100 code rows plus two inline notes, less the 300px viewport.
    assert_eq!(last_viewport.get(), Some((0, 0, 2250.0)));

    window.invoke_jump(40);
    window.invoke_select_file(1);
    window.invoke_jump(20);
    assert_eq!(last_viewport.get(), Some((0, 1, 500.0)));
    window.invoke_select_file(0);
    tick();
    assert_eq!(last_viewport.get(), Some((0, 0, 1000.0)));
    window.invoke_select_file(1);
    tick();
    assert_eq!(last_viewport.get(), Some((0, 1, 500.0)));

    window.set_review_id(1);
    window.set_file_id(0);
    window.invoke_jump(60);
    tick();
    assert_eq!(last_viewport.get(), Some((0, 1, 500.0)));
    // A ReviewView can be reused; the new review has the same file ID, but no jump.
    window.set_review_id(2);
    tick();
    assert_eq!(last_viewport.get(), Some((2, 0, 75.0)));

    window.set_review_id(1);
    window.invoke_jump(60);
    tick();
    reviews[1].set_row_data(0, diff_lines(vec![20], 0.0));
    tick();
    assert_eq!(last_viewport.get(), Some((1, 0, 1525.0)));
}
