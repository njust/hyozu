//! Run with `cargo run --example interactive_legends`.
//! Click legend entries to hide/show bar series and pie slices.

use iced::Widget as _;
use iced::widget::{column, row, text};
use iced::{Fill, Task, Theme};

use hyozu::mark::pie;
use hyozu::{LegendConfig, Palette, bar, bars, chart, data, pie as pie_chart};

pub fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .window_size([1320.0, 500.0])
        .title("hyozu • interactive legends")
        .run()
}

struct App {
    grouped: hyozu::Data,
    stacked: hyozu::Data,
    pie: hyozu::Data,
}

impl App {
    fn new() -> Self {
        let series = || {
            bars([
                bar([12, 16, 14, 19]).with_name("Apples"),
                bar([8, 11, 10, 13]).with_name("Oranges"),
                bar([5, 7, 9, 11]).with_name("Pears"),
            ])
        };

        Self {
            grouped: data(series())
                .title("Grouped bars")
                .x_axis_labels(["Q1", "Q2", "Q3", "Q4"])
                .palette(Palette::Categorical)
                .legend(LegendConfig::below().interactive(true)),
            stacked: data(series().stacked())
                .title("Stacked bars")
                .x_axis_labels(["Q1", "Q2", "Q3", "Q4"])
                .palette(Palette::Categorical)
                .legend(LegendConfig::below().interactive(true)),
            pie: data(
                pie_chart([
                    pie::slice(12).name("Apples"),
                    pie::slice(8).name("Oranges"),
                    pie::slice(5).name("Pears"),
                ])
                .labels(pie::label::Label::percent()),
            )
            .title("Pie slices")
            .palette(Palette::Categorical)
            .legend(LegendConfig::below().interactive(true)),
        }
    }

    fn update(&mut self, _: ()) -> Task<()> {
        Task::none()
    }

    fn view(&self) -> iced::Element<'_, ()> {
        column![
            text("Click any legend entry to hide it; click again to restore it."),
            row![
                chart(&self.grouped).design(&Theme::Light).width(Fill).height(Fill),
                chart(&self.stacked).design(&Theme::Light).width(Fill).height(Fill),
                chart(&self.pie).design(&Theme::Light).width(Fill).height(Fill),
            ]
            .spacing(16)
            .height(Fill),
        ]
        .spacing(12)
        .padding(20)
        .boxed()
    }
}
