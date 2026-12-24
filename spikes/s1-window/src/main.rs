use gpui_kit::component::button::*;
use gpui_kit::*;

struct Hello;

impl Render for Hello {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .child(div().w(px(236.)).h_full().bg(rgba(0x2b2e35a0)))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .bg(rgb(0x17191d))
                    .p_4()
                    .child(Button::new("ok").primary().label("Open pull request")),
            )
    }
}

fn main() {
    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);
        let options = WindowOptions {
            window_background: WindowBackgroundAppearance::Blurred,
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Hello)).detach_and_log_err(cx);
    });
}
