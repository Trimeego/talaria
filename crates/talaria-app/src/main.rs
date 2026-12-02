//! Talaria: wires the gateway supervisor (tokio, on its own threads) to the gpui window.

mod backend;

use gpui::{App, AppContext, Application};
use talaria_ui::{open_main_window, Model};
use tokio::sync::mpsc::unbounded_channel;

fn main() {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let (actions_tx, actions_rx) = unbounded_channel();
    let (ui_tx, mut ui_rx) = unbounded_channel::<backend::UiUpdate>();
    let _guard = rt.enter();
    rt.spawn(backend::run(actions_rx, ui_tx));

    Application::new().run(move |cx: &mut App| {
        talaria_ui::init(cx);
        let model = cx.new(|_| Model::new(actions_tx));
        open_main_window(cx, model.clone());
        cx.spawn(async move |cx| {
            while let Some(update) = ui_rx.recv().await {
                if model
                    .update(cx, |m, cx| m.update_state(cx, |s| update.apply(s)))
                    .is_err()
                {
                    break; // the app is closing
                }
            }
        })
        .detach();
    });
}
