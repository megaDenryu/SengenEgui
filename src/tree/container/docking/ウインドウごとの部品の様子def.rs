//! @external egui は、押した部品と開いているメニューを、ウインドウ（ビューポート）ごとに分けて持ち、今描いているウインドウの分しか答えない。
//! 利用する側はメインのウインドウの実行の中でしか問い合わせられないため、メインでないウインドウの分は、容器がそのウインドウを描き終えた所で控えて渡す。

use super::component_id::容器の部品の識別子;
use crate::layer::重なりの層;
use crate::measure::{縦横の論理画素, 論理画素の矩形};
use crate::panel_layout::ウインドウの番号;
use crate::tree::container::このウインドウにこの描画でモーダルを出したか;

/// 押した部品とは、この描画でマウスのボタンを押して離した部品の、見えている矩形と、押した点の組のことである。
/// どちらも、部品のあるウインドウの左上を原点とする論理画素で測る。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct 押した部品 {
    見えている矩形: 論理画素の矩形,
    押した点: Option<縦横の論理画素>,
}

impl 押した部品 {
    /// 今描いているウインドウで、この描画に押した部品。部品を描いた後に呼ぶ。
    /// @external egui が1回の描画で画面を複数回実行すると、押したことが見えるのは最初の実行だけである。
    pub fn find今描いているウインドウの押した部品(
        eguiの本体: &egui::Context,
    ) -> Option<Self> {
        let 識別子 = eguiの本体.interaction_snapshot(|様子| 様子.clicked)?;
        let 反応 = eguiの本体.read_response(識別子)?;
        let 層の中の矩形 = 反応.rect.intersect(反応.interact_rect);
        let 層の中の点 = 反応.interact_pointer_pos();
        let 変換 = eguiの本体
            .layer_transform_to_global(反応.layer_id)
            .unwrap_or_default();
        Some(Self {
            見えている矩形: 論理画素の矩形::eguiの矩形から作る(
                変換 * 層の中の矩形,
            ),
            押した点: 層の中の点.map(|点| {
                縦横の論理画素::eguiの大きさから作る((変換 * 点).to_vec2())
            }),
        })
    }

    /// 部品のうち、切り取られずに見えている矩形。
    pub const fn 見えている矩形(self) -> 論理画素の矩形 {
        self.見えている矩形
    }

    /// 押した点。
    pub const fn 押した点(self) -> Option<縦横の論理画素> {
        self.押した点
    }
}

/// メインでないウインドウの部品の様子とは、メインでないウインドウ1つについての、直近に描き終えた時点でメニューを開いていたかと、
/// モーダルを出していたかと、OS の入力の焦点があったかと、ポインタの下でパネルがいちばん手前だったかと、その描画で押した部品の組のことである。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct メインでないウインドウの部品の様子 {
    番号: ウインドウの番号,
    メニューを開いているか: bool,
    モーダルを出したか: bool,
    入力の焦点があるか: bool,
    ポインタの下でパネルがいちばん手前か: bool,
    押した部品: Option<押した部品>,
}

impl メインでないウインドウの部品の様子 {
    pub(super) fn まだ描いていない(番号: ウインドウの番号) -> Self {
        Self {
            番号,
            メニューを開いているか: false,
            モーダルを出したか: false,
            入力の焦点があるか: false,
            ポインタの下でパネルがいちばん手前か: false,
            押した部品: None,
        }
    }

    // @contract そのウインドウを描き終えた所で、そのウインドウの実行の中で呼ぶ。
    // 同じ描画で複数回実行したときは、押した部品は見えた回のものを残し、ほかは最後の回のものにする。
    pub(super) fn with描き終えた様子(self, eguiの本体: &egui::Context) -> Self {
        Self {
            メニューを開いているか: egui::Popup::is_any_open(eguiの本体),
            モーダルを出したか:
                このウインドウにこの描画でモーダルを出したか(eguiの本体),
            入力の焦点があるか: eguiの本体.input(|入力| 入力.focused),
            ポインタの下でパネルがいちばん手前か:
                ポインタの下でパネルがいちばん手前か(eguiの本体),
            押した部品:
                押した部品::find今描いているウインドウの押した部品(eguiの本体).or(self.押した部品),
            ..self
        }
    }

    /// どのウインドウか。
    pub const fn 番号(self) -> ウインドウの番号 {
        self.番号
    }

    /// メニュー・右クリックのメニュー・選択欄の一覧・色を選ぶ画面のどれかを開いていたか。
    pub const fn メニューを開いているか(self) -> bool {
        self.メニューを開いているか
    }

    /// そのウインドウに `モーダル` を出していたか。
    pub const fn モーダルを出したか(self) -> bool {
        self.モーダルを出したか
    }

    /// そのウインドウに OS の入力の焦点があったか。
    pub const fn 入力の焦点があるか(self) -> bool {
        self.入力の焦点があるか
    }

    /// ポインタがウインドウの中にあり、その下で、浮かぶウィンドウ・開いたメニュー・モーダルがパネルを覆っていないか。
    pub const fn ポインタの下でパネルがいちばん手前か(self) -> bool {
        self.ポインタの下でパネルがいちばん手前か
    }

    /// 直近の描画で押した部品。押していない描画では無い。
    pub const fn 押した部品(self) -> Option<押した部品> {
        self.押した部品
    }
}

// @external パネルは、どのウインドウでも、egui の中央の区画の層（背景の層）へ描かれる。
fn ポインタの下でパネルがいちばん手前か(eguiの本体: &egui::Context) -> bool {
    let パネルの層 = 重なりの層::パネルの地.egui上の層(egui::LayerId::background().id);
    eguiの本体
        .input(|入力| 入力.pointer.interact_pos())
        .and_then(|位置| eguiの本体.layer_id_at(位置))
        == Some(パネルの層)
}

// @contract 描画のたびに丸ごと置き換える。閉じたウインドウの分は、次の描画で消える。
#[derive(Clone, Default)]
pub(crate) struct 部品の様子の控え(Vec<メインでないウインドウの部品の様子>);

impl 部品の様子の控え {
    fn 記憶の識別子(部品: 容器の部品の識別子) -> egui::Id {
        部品
            .eguiの識別子()
            .with("メインでないウインドウの部品の様子")
    }

    pub(super) fn 一時記憶へ置く(
        eguiの本体: &egui::Context,
        部品: 容器の部品の識別子,
        様子list: Vec<メインでないウインドウの部品の様子>,
    ) {
        eguiの本体.data_mut(|記憶| {
            記憶.insert_temp(Self::記憶の識別子(部品), Self(様子list));
        });
    }

    pub(crate) fn read一時記憶(
        eguiの本体: &egui::Context,
        部品: 容器の部品の識別子,
    ) -> Vec<メインでないウインドウの部品の様子> {
        eguiの本体
            .data(|記憶| 記憶.get_temp::<Self>(Self::記憶の識別子(部品)))
            .unwrap_or_default()
            .0
    }
}

/// @external egui は、メニューの外を押したことを、メニューを開いたウインドウの中でしか見ない。ほかのウインドウを押してもメニューが開いたまま残るため、
/// ウインドウが入力の焦点を失った描画で閉じる。
/// @external `Popup::close_all` は、全部のウインドウのメニューを閉じる。先に描いたウインドウがこの描画で開いたメニューまで消すので使わない。
/// egui は、ウインドウごとに1つだけ持つ開いたメニューの識別子を答えないので、名前の決まったものへ置き換えてから、それを閉じる。
pub(super) fn 入力の焦点を失ったウインドウのメニューを閉じる(
    eguiの本体: &egui::Context,
) {
    let 失ったか = eguiの本体.input(|入力| {
        入力
            .events
            .iter()
            .any(|出来事| matches!(出来事, egui::Event::WindowFocused(false)))
    });
    if 失ったか {
        let 置き換え = egui::Id::new("sengen_egui::閉じるために置き換えたメニュー");
        egui::Popup::open_id(eguiの本体, 置き換え);
        egui::Popup::close_id(eguiの本体, 置き換え);
    }
}
