//! 描画の出力の読み取り。時刻や落とされたファイルを指定した入力で1フレーム描画し、出力と発した応答を返す。
//! 出力からは、描いた文字と、egui が求めた次の描き直しまでの時間を読み取る。

use std::time::Duration;

use sengen_egui::ノード;

/// 入力を指定して1フレーム描画し、発した応答と egui の出力を返す。
pub fn 入力を指定して描画する<M: Clone>(
    eguiの本体: &egui::Context,
    入力: egui::RawInput,
    木を組む: &dyn Fn() -> ノード<M>,
) -> (Vec<M>, egui::FullOutput) {
    let mut 集まり = Vec::new();
    let 出力 = eguiの本体.run(入力, |eguiの本体| {
        egui::CentralPanel::default().show(eguiの本体, |ui| {
            集まり.extend(木を組む().描画して集める(ui));
        });
    });
    (集まり, 出力)
}

/// 新しい egui の本体で、何も入力せずに2フレーム描き、2フレーム目の出力を返す。最初のフレームは配置と大きさを決めるためだけに描く。
pub fn 二回描いた出力<M: Clone>(
    木を組む: &dyn Fn() -> ノード<M>
) -> egui::FullOutput {
    let eguiの本体 = egui::Context::default();
    let _ = 入力を指定して描画する(&eguiの本体, egui::RawInput::default(), 木を組む);
    入力を指定して描画する(&eguiの本体, egui::RawInput::default(), 木を組む).1
}

/// 時刻（起動からの秒）を指定して1フレーム描画し、egui の出力を返す。
pub fn 時刻を指定して描画する<M: Clone>(
    eguiの本体: &egui::Context,
    秒: f64,
    木を組む: &dyn Fn() -> ノード<M>,
) -> egui::FullOutput {
    let 入力 = egui::RawInput {
        time: Some(秒),
        ..Default::default()
    };
    入力を指定して描画する(eguiの本体, 入力, 木を組む).1
}

/// 出力の図形の中に、指定の文字列をそのまま描いた文字があるか。
pub fn 文字を描いたか(出力: &egui::FullOutput, 文字列: &str) -> bool {
    出力
        .shapes
        .iter()
        .any(|切り抜いた図形| 図形に文字があるか(&切り抜いた図形.shape, 文字列))
}

fn 図形に文字があるか(図形: &egui::Shape, 文字列: &str) -> bool {
    match 図形 {
        egui::Shape::Text(文字の図形) => 文字の図形.galley.text() == 文字列,
        egui::Shape::Vec(図形一覧) => {
            図形一覧.iter().any(|中| 図形に文字があるか(中, 文字列))
        }
        _ => false,
    }
}

/// 出力が求めた、次の描き直しまでの時間。
pub fn 描き直しまでの時間(出力: &egui::FullOutput) -> Duration {
    出力
        .viewport_output
        .get(&egui::ViewportId::ROOT)
        .map_or(Duration::MAX, |ウィンドウ| ウィンドウ.repaint_delay)
}

/// 出力の図形の中で、指定の文字列で始まる文字のうち、切り抜きの範囲の中に中心がある（見えている）ものの数。
/// スクロールする一覧の、枠からはみ出して見えない項目は数えない。
pub fn 見えている文字の数(出力: &egui::FullOutput, 先頭の文字列: &str) -> usize {
    出力
        .shapes
        .iter()
        .map(|切り抜いた図形| {
            図形の見えている文字の数(
                &切り抜いた図形.shape,
                切り抜いた図形.clip_rect,
                先頭の文字列,
            )
        })
        .sum()
}

fn 図形の見えている文字の数(
    図形: &egui::Shape,
    切り抜き: egui::Rect,
    先頭の文字列: &str,
) -> usize {
    match 図形 {
        egui::Shape::Text(文字の図形) => usize::from(
            文字の図形.galley.text().starts_with(先頭の文字列)
                && 切り抜き.contains(文字の図形.visual_bounding_rect().center()),
        ),
        egui::Shape::Vec(図形一覧) => 図形一覧
            .iter()
            .map(|中| 図形の見えている文字の数(中, 切り抜き, 先頭の文字列))
            .sum(),
        _ => 0,
    }
}

/// ポインタを指定の位置へ置いたまま10フレーム描き、最後のフレームの出力を返す。
/// 説明がすぐ出るよう、出るまでの待ちと、ポインタが止まるまでの待ちを無くす。
pub fn ポインタを置いて描いた出力<M: Clone>(
    位置: egui::Pos2,
    木を組む: &dyn Fn() -> ノード<M>,
) -> egui::FullOutput {
    let eguiの本体 = egui::Context::default();
    eguiの本体.style_mut(|様式| {
        様式.interaction.tooltip_delay = 0.0;
        様式.interaction.show_tooltips_only_when_still = false;
    });
    let mut 出力 = egui::FullOutput::default();
    for 番号 in 0..10 {
        let 出来事 = if 番号 == 0 {
            vec![egui::Event::PointerMoved(位置)]
        } else {
            vec![]
        };
        let 入力 = egui::RawInput {
            events: 出来事,
            ..Default::default()
        };
        出力 = 入力を指定して描画する(&eguiの本体, 入力, 木を組む).1;
    }
    出力
}
