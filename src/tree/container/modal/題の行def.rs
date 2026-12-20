//! モーダルの題の行。中身の上に、題名を左右の中央に、閉じるボタンを右の端の下にそろえて置く。
//! 閉じるボタンを題の行の下にそろえるのは、題名の部品が上に余白を持つとき(装飾の冠の下に題名を置くときなど)、閉じるボタンを題名の文字と同じ高さに並べるためである。
//! 題の行は中身の幅に合わせて置くので、中身を描いた後でないと置けない。そこで中身を描く前に、前の回に描いた題の行の高さだけ場所を空け、
//! 中身の幅を前の回の題の行の幅以上にしてから中身を描き、中身を描いた後に、空けた場所へ題の行を置く。
//! 題の行の大きさが前の回と違えば、egui に同じ入力でもう一度描くよう求める(`request_discard`)。最初に開いた回は、egui が大きさだけを測る見えない回なので、利用者には見えない。

use crate::icon::アイコン;
use crate::tree::{ノード, 子を順に描画する};
use crate::ui::{アイコンのボタン, ボタン};

const 題名と閉じるボタンの間: f32 = 8.0;

/// モーダルの題の行とは、モーダルの中身の上に置く、題名と、閉じたら の応答があるときの閉じるボタンの記述のことである。
pub(crate) struct モーダルの題の行<M> {
    題名: Box<ノード<M>>,
}

/// 空けた題の行とは、中身を描く前に空けた題の行の場所と、前の回に描いた題の行の大きさの組のことである。
pub(crate) struct 空けた題の行 {
    上端: f32,
    前の大きさ: egui::Vec2,
    控えの識別子: egui::Id,
}

impl 空けた題の行 {
    /// 中身を描く前に、前の回に描いた題の行の高さだけ場所を空け、中身の幅を前の回の題の行の幅以上にする。
    pub(crate) fn 空ける(
        内側: &mut egui::Ui,
        モーダルの識別子: egui::Id,
    ) -> Self {
        let 控えの識別子 = モーダルの識別子.with("題の行の大きさ");
        let 前の大きさ = 内側
            .ctx()
            .data(|控え| 控え.get_temp::<egui::Vec2>(控えの識別子))
            .unwrap_or(egui::Vec2::ZERO);
        内側.set_min_width(前の大きさ.x);
        let (_, 空けた矩形) =
            内側.allocate_space(egui::vec2(0.0, 前の大きさ.y));
        Self {
            上端: 空けた矩形.top(),
            前の大きさ,
            控えの識別子,
        }
    }

}

impl<M> モーダルの題の行<M> {
    pub(crate) fn new(題名: ノード<M>) -> Self {
        Self { 題名: Box::new(題名) }
    }
}

impl<M: 'static> モーダルの題の行<M> {
    pub(crate) fn 写す<N: 'static>(
        self,
        応答を変換する: &std::rc::Rc<dyn Fn(M) -> N>,
    ) -> モーダルの題の行<N> {
        モーダルの題の行 {
            題名: Box::new(self.題名.rcで写す(応答を変換する.clone())),
        }
    }
}

impl<M: Clone> モーダルの題の行<M> {
    /// 中身を描いた後に、空けた場所へ題の行を置き、題名の矩形を返す。閉じたら の応答があれば、右の端に閉じるボタンを置く。
    /// 閉じるボタンは、閉じる印のアイコンがあればそのアイコンだけのボタン、無ければ枠の無い「×」のボタンである。
    pub(crate) fn 置く(
        &self,
        空けた: 空けた題の行,
        内側: &mut egui::Ui,
        閉じたら: Option<&M>,
        閉じる印: Option<&アイコン>,
        発行した応答: &mut Vec<M>,
    ) -> egui::Rect {
        let 中身 = 内側.min_rect();
        let 行 = egui::Rect::from_min_size(
            egui::pos2(中身.left(), 空けた.上端),
            egui::vec2(中身.width(), 空けた.前の大きさ.y),
        );
        let 閉じるボタンの矩形 = 閉じたら.map(|応答| {
            閉じるボタンを置く(内側, 行, 応答, 閉じる印, 発行した応答)
        });
        let mut 題名の欄 = 内側.new_child(
            egui::UiBuilder::new()
                .max_rect(行)
                .layout(egui::Layout::top_down(egui::Align::Center)),
        );
        子を順に描画する(
            std::slice::from_ref(&*self.題名),
            &mut 題名の欄,
            発行した応答,
        );
        let 題名の矩形 = 題名の欄.min_rect();
        let 閉じるボタンの幅と間 = 閉じるボタンの矩形
            .map_or(0.0, |矩形| 矩形.width() + 題名と閉じるボタンの間);
        let 要る大きさ = egui::vec2(
            題名の矩形.width() + 2.0 * 閉じるボタンの幅と間,
            閉じるボタンの矩形
                .map_or(題名の矩形.height(), |矩形| 矩形.height())
                .max(題名の矩形.height()),
        );
        大きさが変わったら描き直しを求める(内側.ctx(), &空けた, 要る大きさ);
        題名の矩形
    }
}

// @explain 行の右の端の下に閉じるボタンを置き、ボタンの矩形を返す。
fn 閉じるボタンを置く<M: Clone>(
    内側: &mut egui::Ui,
    行: egui::Rect,
    応答: &M,
    閉じる印: Option<&アイコン>,
    発行した応答: &mut Vec<M>,
) -> egui::Rect {
    let ボタンのノード: ノード<M> = match 閉じる印 {
        Some(印) => アイコンのボタン(印, "閉じる", 応答.clone()).into(),
        None => ボタン("×", 応答.clone()).枠なし().into(),
    };
    let mut 右の端 = 内側.new_child(
        egui::UiBuilder::new()
            .max_rect(行)
            .layout(egui::Layout::right_to_left(egui::Align::Max)),
    );
    子を順に描画する(
        std::slice::from_ref(&ボタンのノード),
        &mut 右の端,
        発行した応答,
    );
    右の端.min_rect()
}

// @explain 題の行の要る大きさを次の回のために覚え、前の回と違えば egui に同じ入力でもう一度描くよう求める。
fn 大きさが変わったら描き直しを求める(
    ctx: &egui::Context,
    空けた: &空けた題の行,
    要る大きさ: egui::Vec2,
) {
    if 要る大きさ == 空けた.前の大きさ {
        return;
    }
    ctx.data_mut(|控え| 控え.insert_temp(空けた.控えの識別子, 要る大きさ));
    ctx.request_discard("モーダルの題の行の大きさが変わった");
}
