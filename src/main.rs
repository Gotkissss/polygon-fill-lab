// Rellenado de polígonos usando el algoritmo de Scanline Fill (par-impar / even-odd)
// y escritura manual de un archivo BMP de 24 bits (sin dependencias externas).

const WIDTH: usize = 800;
const HEIGHT: usize = 450;

#[derive(Clone, Copy)]
struct Color(u8, u8, u8); // R, G, B

struct Canvas {
    width: usize,
    height: usize,
    pixels: Vec<Color>,
}

impl Canvas {
    fn new(width: usize, height: usize, background: Color) -> Self {
        Canvas {
            width,
            height,
            pixels: vec![background; width * height],
        }
    }

    fn set_pixel(&mut self, x: i64, y: i64, color: Color) {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return;
        }
        let idx = y as usize * self.width + x as usize;
        self.pixels[idx] = color;
    }

    fn draw_line(&mut self, p0: (f64, f64), p1: (f64, f64), color: Color) {
        let (mut x0, mut y0) = (p0.0.round() as i64, p0.1.round() as i64);
        let (x1, y1) = (p1.0.round() as i64, p1.1.round() as i64);

        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;

        loop {
            self.set_pixel(x0, y0, color);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }

    fn fill_polygons(&mut self, contours: &[Vec<(f64, f64)>], fill_color: Color) {
        let mut min_y = f64::MAX;
        let mut max_y = f64::MIN;
        for contour in contours {
            for &(_, y) in contour {
                if y < min_y {
                    min_y = y;
                }
                if y > max_y {
                    max_y = y;
                }
            }
        }

        let y_start = min_y.floor().max(0.0) as i64;
        let y_end = max_y.ceil().min(self.height as f64 - 1.0) as i64;

        for y in y_start..=y_end {
            let scan_y = y as f64 + 0.5;

            let mut intersections: Vec<f64> = Vec::new();

            for contour in contours {
                let n = contour.len();
                for i in 0..n {
                    let (x1, y1) = contour[i];
                    let (x2, y2) = contour[(i + 1) % n];

                    if (y1 - y2).abs() < f64::EPSILON {
                        continue;
                    }

                    let (y_min, y_max) = if y1 < y2 { (y1, y2) } else { (y2, y1) };
                    if scan_y >= y_min && scan_y < y_max {
                        let t = (scan_y - y1) / (y2 - y1);
                        let x = x1 + t * (x2 - x1);
                        intersections.push(x);
                    }
                }
            }

            intersections.sort_by(|a, b| a.partial_cmp(b).unwrap());

            let mut i = 0;
            while i + 1 < intersections.len() {
                let x_start = intersections[i].round() as i64;
                let x_end = intersections[i + 1].round() as i64;
                for x in x_start..x_end {
                    self.set_pixel(x, y, fill_color);
                }
                i += 2;
            }
        }
    }

    fn stroke_polygon(&mut self, contour: &[(f64, f64)], line_color: Color) {
        let n = contour.len();
        for i in 0..n {
            let p0 = contour[i];
            let p1 = contour[(i + 1) % n];
            self.draw_line(p0, p1, line_color);
        }
    }

    fn write_bmp(&self, path: &str) -> std::io::Result<()> {
        use std::io::Write;

        let row_padding = (4 - (self.width * 3) % 4) % 4;
        let row_size = self.width * 3 + row_padding;
        let pixel_data_size = row_size * self.height;
        let file_size = 54 + pixel_data_size;

        let mut buffer = Vec::with_capacity(file_size);

        buffer.extend_from_slice(b"BM");
        buffer.extend_from_slice(&(file_size as u32).to_le_bytes());
        buffer.extend_from_slice(&0u16.to_le_bytes());
        buffer.extend_from_slice(&0u16.to_le_bytes());
        buffer.extend_from_slice(&54u32.to_le_bytes());

        buffer.extend_from_slice(&40u32.to_le_bytes());
        buffer.extend_from_slice(&(self.width as i32).to_le_bytes());
        buffer.extend_from_slice(&(self.height as i32).to_le_bytes());
        buffer.extend_from_slice(&1u16.to_le_bytes());
        buffer.extend_from_slice(&24u16.to_le_bytes());
        buffer.extend_from_slice(&0u32.to_le_bytes());
        buffer.extend_from_slice(&(pixel_data_size as u32).to_le_bytes());
        buffer.extend_from_slice(&2835u32.to_le_bytes());
        buffer.extend_from_slice(&2835u32.to_le_bytes());
        buffer.extend_from_slice(&0u32.to_le_bytes());
        buffer.extend_from_slice(&0u32.to_le_bytes());

        for y in (0..self.height).rev() {
            for x in 0..self.width {
                let Color(r, g, b) = self.pixels[y * self.width + x];
                buffer.push(b);
                buffer.push(g);
                buffer.push(r);
            }
            for _ in 0..row_padding {
                buffer.push(0);
            }
        }

        let mut file = std::fs::File::create(path)?;
        file.write_all(&buffer)?;
        Ok(())
    }
}

fn main() -> std::io::Result<()> {
    let white = Color(255, 255, 255);
    let mut canvas = Canvas::new(WIDTH, HEIGHT, white);

    let poligono1: Vec<(f64, f64)> = vec![
        (165.0, 380.0), (185.0, 360.0), (180.0, 330.0), (207.0, 345.0),
        (233.0, 330.0), (230.0, 360.0), (250.0, 380.0), (220.0, 385.0),
        (205.0, 410.0), (193.0, 383.0),
    ];

    let poligono2: Vec<(f64, f64)> = vec![
        (321.0, 335.0), (288.0, 286.0), (339.0, 251.0), (374.0, 302.0),
    ];

    let poligono3: Vec<(f64, f64)> = vec![
        (377.0, 249.0), (411.0, 197.0), (436.0, 249.0),
    ];

    let poligono4: Vec<(f64, f64)> = vec![
        (413.0, 177.0), (448.0, 159.0), (502.0, 88.0), (553.0, 53.0),
        (535.0, 36.0), (676.0, 37.0), (660.0, 52.0), (750.0, 145.0),
        (761.0, 179.0), (672.0, 192.0), (659.0, 214.0), (615.0, 214.0),
        (632.0, 230.0), (580.0, 230.0), (597.0, 215.0), (552.0, 214.0),
        (517.0, 144.0), (466.0, 180.0),
    ];

    let poligono5: Vec<(f64, f64)> = vec![
        (682.0, 175.0), (708.0, 120.0), (735.0, 148.0), (739.0, 170.0),
    ];

    let color_relleno_1 = Color(230, 126, 34);
    let color_linea_1 = Color(120, 60, 10);

    let color_relleno_2 = Color(52, 152, 219);
    let color_linea_2 = Color(20, 70, 110);

    let color_relleno_3 = Color(46, 204, 113);
    let color_linea_3 = Color(20, 100, 55);

    let color_relleno_4 = Color(155, 89, 182);
    let color_linea_4 = Color(70, 30, 90);

    canvas.fill_polygons(&[poligono1.clone()], color_relleno_1);
    canvas.fill_polygons(&[poligono2.clone()], color_relleno_2);
    canvas.fill_polygons(&[poligono3.clone()], color_relleno_3);
    canvas.fill_polygons(&[poligono4.clone(), poligono5.clone()], color_relleno_4);

    canvas.stroke_polygon(&poligono1, color_linea_1);
    canvas.stroke_polygon(&poligono2, color_linea_2);
    canvas.stroke_polygon(&poligono3, color_linea_3);
    canvas.stroke_polygon(&poligono4, color_linea_4);
    canvas.stroke_polygon(&poligono5, color_linea_4);

    canvas.write_bmp("out.bmp")?;
    println!("out.bmp generado correctamente ({}x{})", WIDTH, HEIGHT);

    Ok(())
}
