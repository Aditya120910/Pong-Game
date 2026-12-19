use macroquad::prelude::*;

pub fn comp_position(centre: f32, ballpost: f32) -> i8 {
    if centre > ballpost {
        return -1;
    } else if centre < ballpost {
        return 1;
    } else {
        return 0;
    }
}

pub fn circle_hits_rect(ball: &Circle, paddle: &Rect) -> bool {
    let closest_x = clamp(ball.x, paddle.x, paddle.x + paddle.w);
    let closest_y = clamp(ball.y, paddle.y, paddle.y + paddle.h);
    let dx = ball.x - closest_x;
    let dy = ball.y - closest_y;
    (dx * dx + dy * dy) <= (ball.r * ball.r)
}
