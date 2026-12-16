//! 出力の図形の読み取り。入れ子の図形を平らに並べ、色で塗った矩形や、色の線を探す。

/// 出力の図形を、入れ子を開いて平らに並べる。
pub fn 平らな図形(出力: &egui::FullOutput) -> Vec<egui::Shape> {
    let mut 集まり = Vec::new();
    for 切り抜いた図形 in &出力.shapes {
        平らに並べる(&切り抜いた図形.shape, &mut 集まり);
    }
    集まり
}

fn 平らに並べる(図形: &egui::Shape, 集まり: &mut Vec<egui::Shape>) {
    match 図形 {
        egui::Shape::Vec(一覧) => 一覧.iter().for_each(|中| 平らに並べる(中, 集まり)),
        _ => 集まり.push(図形.clone()),
    }
}

/// 指定の色で塗った矩形の一覧。
pub fn 塗った矩形(
    図形一覧: &[egui::Shape],
    色: egui::Color32,
) -> Vec<egui::epaint::RectShape> {
    図形一覧
        .iter()
        .filter_map(|図形| match 図形 {
            egui::Shape::Rect(矩形) if 矩形.fill == 色 => Some(矩形.clone()),
            _ => None,
        })
        .collect()
}

/// 指定の色の線で引いた折れ線と線分の点列の一覧。
pub fn 色の折れ線(図形一覧: &[egui::Shape], 色: egui::Color32) -> Vec<Vec<egui::Pos2>> {
    図形一覧
        .iter()
        .filter_map(|図形| match 図形 {
            egui::Shape::Path(経路) => match &経路.stroke.color {
                egui::epaint::ColorMode::Solid(線の色) if *線の色 == 色 => {
                    Some(経路.points.clone())
                }
                _ => None,
            },
            egui::Shape::LineSegment { points, stroke } if stroke.color == 色 => {
                Some(points.to_vec())
            }
            _ => None,
        })
        .collect()
}

/// 画像(テクスチャ)を貼った矩形の一覧。アイコンは画像で描くため、描いたアイコンの数になる。矩形の塗りの色が、画像へ掛けた色である。
pub fn 画像を貼った矩形(出力: &egui::FullOutput) -> Vec<egui::epaint::RectShape> {
    平らな図形(出力)
        .into_iter()
        .filter_map(|図形| match 図形 {
            egui::Shape::Rect(矩形) if 矩形.brush.is_some() => Some(矩形),
            _ => None,
        })
        .collect()
}
