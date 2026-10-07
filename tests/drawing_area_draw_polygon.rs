//! 二次元の描画の欄が、図の矩形から作った凸多角形を、視点で写した4つの角で塗り、付けた縁を同じ角を結ぶ閉じた線で引くことを確かめる。
//! 視点は図の原点を欄の(100, 100)へ置き、図の長さ1を2論理画素で描く。

mod common;

use common::drawing_area_shapes::{描いた図形, 欄だけの木};
use sengen_egui::{図の凸多角形, 図の点, 図の矩形, 画素, 線の描き方, 色};

#[test]
fn 矩形から作った凸多角形は写した4つの角を塗り_縁を閉じた線で引く() {
    let eguiの本体 = egui::Context::default();
    let 矩形 = 図の矩形::二つの角から作る(
        図の点::生成する(10.0, 10.0),
        図の点::生成する(0.0, 0.0),
    );
    let 図形一覧 = 描いた図形(&eguiの本体, &|| {
        欄だけの木(|欄| {
            欄.図形を置く(
                図の凸多角形::矩形から作る(矩形, 色::BLUE)
                    .縁を付ける(線の描き方::生成する(画素(3.0), 色::YELLOW)),
            )
        })
    });
    let 道の一覧: Vec<(egui::Color32, bool, Vec<egui::Vec2>)> = 図形一覧
        .iter()
        .filter_map(|(切り抜き, 図形)| match 図形 {
            egui::Shape::Path(道) => Some((
                道.fill,
                道.closed,
                道.points.iter().map(|点| *点 - 切り抜き.min).collect(),
            )),
            _ => None,
        })
        .collect();
    let 角 = vec![
        egui::vec2(100.0, 100.0),
        egui::vec2(120.0, 100.0),
        egui::vec2(120.0, 120.0),
        egui::vec2(100.0, 120.0),
    ];
    assert_eq!(
        道の一覧,
        vec![(色::BLUE, true, 角.clone()), (色::TRANSPARENT, true, 角)]
    );
}
