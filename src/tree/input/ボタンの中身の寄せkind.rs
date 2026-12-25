//! @coupled egui のボタンは寄せを渡す公開の関数を持たないので、左に寄せるときは末尾へ空きを埋める部品を足し、置く間だけ `icon_spacing` を0にして、絵と文字の間は元の間隔と同じ幅の部品で空ける。
//! ボタンの大きさは寄せによらず同じなので、大きさの見積もり(`文字つきボタンの見積もりdef.rs`)は寄せを読まない。

use egui::AtomExt as _;

/// ボタンの中身の寄せとは、ボタンの幅が中身より広いときに、文字と前の絵をどこへ置くかの区別のことである。
#[derive(Clone, Copy)]
pub(super) enum ボタンの中身の寄せKind {
    置く先の配置に従う,
    左,
}

impl ボタンの中身の寄せKind {
    /// 絵と文字を組んだ egui のボタンの土台を返す。
    pub(super) fn 土台を組む(
        self,
        ui: &egui::Ui,
        画像: Option<egui::Image<'static>>,
        文字: Option<egui::WidgetText>,
    ) -> 寄せを決めたボタン {
        let 土台 = match self {
            Self::置く先の配置に従う => egui::Button::opt_image_and_text(画像, 文字),
            Self::左 => egui::Button::new(左に寄せた中身(ui, 画像, 文字)),
        };
        寄せを決めたボタン {
            土台,
            寄せ: self,
        }
    }
}

/// @contract 中身の組み方と置き方は寄せで対になるので、egui のボタンを取り出す関数を持たず、`置く` だけで置く。
pub(super) struct 寄せを決めたボタン {
    土台: egui::Button<'static>,
    寄せ: ボタンの中身の寄せKind,
}

impl 寄せを決めたボタン {
    /// 枠・塗り・最小幅などの指定を、egui のボタンへ重ねる。
    pub(super) fn with土台(
        self,
        重ねる: impl FnOnce(egui::Button<'static>) -> egui::Button<'static>,
    ) -> Self {
        Self {
            土台: 重ねる(self.土台),
            ..self
        }
    }

    pub(super) fn 置く(self, ui: &mut egui::Ui, 有効: bool) -> egui::Response {
        match self.寄せ {
            ボタンの中身の寄せKind::置く先の配置に従う => {
                ui.add_enabled(有効, self.土台)
            }
            ボタンの中身の寄せKind::左 => {
                let 元の間隔 = ui.spacing().icon_spacing;
                ui.spacing_mut().icon_spacing = 0.0;
                let 反応 = ui.add_enabled(有効, self.土台);
                ui.spacing_mut().icon_spacing = 元の間隔;
                反応
            }
        }
    }
}

// @coupled 絵の高さの上限は、`Button::opt_image_and_text` が絵へ適用する上限と同じにする。
fn 左に寄せた中身(
    ui: &egui::Ui,
    画像: Option<egui::Image<'static>>,
    文字: Option<egui::WidgetText>,
) -> egui::Atoms<'static> {
    let mut 中身 = egui::Atoms::default();
    let 絵と文字の両方があるか = 画像.is_some() && 文字.is_some();
    if let Some(画像) = 画像 {
        中身.push_right(egui::Atom::from(画像).atom_max_height_font_size(ui));
    }
    if 絵と文字の両方があるか {
        中身.push_right(egui::Atom {
            size: Some(egui::vec2(ui.spacing().icon_spacing, 0.0)),
            ..egui::Atom::default()
        });
    }
    if let Some(文字) = 文字 {
        中身.push_right(文字);
    }
    中身.push_right(egui::Atom::grow());
    中身
}
