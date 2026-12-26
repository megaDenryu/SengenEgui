//! まとめた図を三角形に分け、分けた結果を egui の一時記憶に置いて使い回す。
//! ポインタを動かすだけの描画では分ける条件も置き場所も変わらず、同じ `Arc` のメッシュを置く。
//! 描画の終わりに、その描画で置かなかった結果を捨てる。映す物を替えるか欄を閉じると、前の結果は残らない。
//! @coupled egui の既製のメッシュは、置く側が同じ `Arc` を返し続ければ、描画の下の層が使い回せる。

use std::collections::HashMap;
use std::sync::Arc;

use super::まとめた図def::まとめた図;
use super::分ける条件def::{分ける条件, 画素の条件};
use crate::tree::input::drawing_area::coordinate_map::欄の座標の写し;

#[derive(Clone)]
struct 分けた結果 {
    条件: 分ける条件,
    基準のメッシュ: Arc<egui::Mesh>,
    移動: egui::Vec2,
    置くメッシュ: Arc<egui::Mesh>,
}

#[derive(Clone)]
struct 置いた結果 {
    結果: 分けた結果,
    ウインドウ: egui::ViewportId, // 描画の番号はウインドウごとに進むので、別のウインドウの結果と比べない
    置いた描画の番号: u64,
}

/// 分けた結果の全部。egui の一時記憶に1つだけ置く。
#[derive(Clone, Default)]
struct 分けた結果の控え {
    識別子ごとの結果: HashMap<egui::Id, 置いた結果>,
    描画の終わりを受けているか: bool,
}

/// 前の描画の結果が使えればそれを、使えなければ分け直して、欄の筆へ置く。
pub(super) fn 使い回して描く(
    図: まとめた図,
    筆: &egui::Painter,
    写し: &欄の座標の写し,
    識別子: egui::Id,
) {
    let eguiの本体 = 筆.ctx();
    let 原点 = 写し.原点の画面の位置();
    let 基準の原点 = if 図.平行移動で写せるか() {
        egui::Pos2::ZERO
    } else {
        原点
    };
    let 条件 = 分ける条件 {
        図,
        倍率: 写し.倍率(),
        基準の原点,
        画素: 画素の条件::eguiから読む(eguiの本体),
    };
    let 移動 = 原点 - 基準の原点;
    let 前の結果 = eguiの本体
        .data_mut(|記憶| {
            控えを借りる(記憶)
                .識別子ごとの結果
                .get(&識別子)
                .map(|前| 前.結果.clone())
        })
        .filter(|前| 前.条件 == 条件);
    let 結果 = match 前の結果 {
        Some(前) if 前.移動 == 移動 => 前,
        Some(前) => 前.with移動(移動),
        None => 分けた結果::from条件(条件, eguiの本体).with移動(移動),
    };
    筆.add(egui::Shape::Mesh(Arc::clone(&結果.置くメッシュ)));
    結果を控える(識別子, 結果, eguiの本体);
}

fn 控えを借りる(記憶: &mut egui::util::IdTypeMap) -> &mut 分けた結果の控え {
    記憶.get_temp_mut_or_default(egui::Id::new("sengen_egui 分けた結果の控え"))
}

fn 結果を控える(識別子: egui::Id, 結果: 分けた結果, eguiの本体: &egui::Context) {
    let 置いた = 置いた結果 {
        結果,
        ウインドウ: eguiの本体.viewport_id(),
        置いた描画の番号: eguiの本体.cumulative_pass_nr(),
    };
    let 初めてか = eguiの本体.data_mut(|記憶| {
        let 控え = 控えを借りる(記憶);
        控え.識別子ごとの結果.insert(識別子, 置いた);
        !std::mem::replace(&mut 控え.描画の終わりを受けているか, true)
    });
    if 初めてか {
        eguiの本体.on_end_pass(
            "sengen_egui 分けた結果を片付ける",
            Arc::new(描画の終わりに片付ける),
        );
    }
}

/// 終わる描画で置かなかった結果を捨てる。
/// @external 欄の後に置いた字で字の下絵が広がると、小さい円が下絵の違う所を読む。崩れた円を画面に出さないように、同じ描画の中で組み直しを求める。組み直しの回数の上限に当たったときだけ、次の描画で直す。
fn 描画の終わりに片付ける(eguiの本体: &egui::Context) {
    let ウインドウ = eguiの本体.viewport_id();
    let 番号 = eguiの本体.cumulative_pass_nr();
    let 画素 = 画素の条件::eguiから読む(eguiの本体);
    let 下絵が替わったか = eguiの本体.data_mut(|記憶| {
        let 結果の表 = &mut 控えを借りる(記憶).識別子ごとの結果;
        結果の表.retain(|_, 置いた| {
            置いた.ウインドウ != ウインドウ || 置いた.置いた描画の番号 == 番号
        });
        結果の表
            .values()
            .any(|置いた| 置いた.ウインドウ == ウインドウ && 置いた.結果.条件.画素 != 画素)
    });
    if 下絵が替わったか {
        eguiの本体.request_discard("sengen_egui 字の下絵の大きさが替わった");
        if !eguiの本体.will_discard() {
            eguiの本体.request_repaint();
        }
    }
}

impl 分けた結果 {
    fn from条件(条件: 分ける条件, eguiの本体: &egui::Context) -> Self {
        let 基準のメッシュ = Arc::new(条件.分ける(eguiの本体));
        Self {
            条件,
            置くメッシュ: Arc::clone(&基準のメッシュ),
            基準のメッシュ,
            移動: egui::Vec2::ZERO,
        }
    }

    fn with移動(self, 移動: egui::Vec2) -> Self {
        let 置くメッシュ = if 移動 == egui::Vec2::ZERO {
            Arc::clone(&self.基準のメッシュ)
        } else {
            let mut 移したメッシュ = (*self.基準のメッシュ).clone();
            移したメッシュ.translate(移動);
            Arc::new(移したメッシュ)
        };
        Self {
            移動,
            置くメッシュ,
            ..self
        }
    }
}
