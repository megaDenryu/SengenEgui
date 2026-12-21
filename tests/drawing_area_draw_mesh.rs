//! 二次元の描画の欄が、図のメッシュの頂点を視点で欄の位置へ写して描き、頂点の色を変えないことをテストする。
//! 視点は図の原点を欄の(100, 100)へ置き、図の長さ1を2論理画素で描く。

mod common;

use common::drawing_area_shapes::{描いた図形, 欄だけの木};
use sengen_egui::{eguiのメッシュ, 図のメッシュ, 色};

fn 三角形のメッシュ() -> eguiのメッシュ {
    let mut メッシュ = eguiのメッシュ::default();
    メッシュ.colored_vertex(egui::pos2(0.0, 0.0), 色::RED);
    メッシュ.colored_vertex(egui::pos2(10.0, 0.0), 色::RED);
    メッシュ.colored_vertex(egui::pos2(0.0, 10.0), 色::RED);
    メッシュ.add_triangle(0, 1, 2);
    メッシュ
}

#[test]
fn メッシュは頂点を視点で写して描き色を変えない() {
    let eguiの本体 = egui::Context::default();
    let 図形一覧 = 描いた図形(&eguiの本体, &|| {
        欄だけの木(|欄| 欄.図形を置く(図のメッシュ::生成する(三角形のメッシュ())))
    });
    let 描いたメッシュ = 図形一覧.iter().find_map(|(切り抜き, 図形)| match 図形 {
        egui::Shape::Mesh(網) => Some((切り抜き.min.to_vec2(), 網.clone())),
        _ => None,
    });
    let Some((欄の左上, 網)) = 描いたメッシュ else {
        panic!("メッシュが描かれていない");
    };
    assert_eq!(
        網.calc_bounds().translate(-欄の左上),
        egui::Rect::from_min_max(egui::pos2(100.0, 100.0), egui::pos2(120.0, 120.0))
    );
    assert_eq!(網.indices, vec![0, 1, 2]);
    assert!(網.vertices.iter().all(|頂点| 頂点.color == 色::RED));
}
