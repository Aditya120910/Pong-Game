mod comp;
use macroquad::prelude::*;

struct BallSpeed {
    x: f32,
    y: f32,
}

const COMP_PADDLE_SPEED: f32 = 170.0;
const PADDLE_SPEED: f32 = 300.0;
const PADDLE_WIDTH: f32 = 18.0;
const PADDLE_HEIGHT: f32 = 70.0;
const BALL_RADIUS: f32 = 10.0;

#[macroquad::main("Ping-Pog")]
async fn main() {
    let mut player_score: u32 = 0;
    let mut computer_score: u32 = 0;

    let mut ballv = BallSpeed {
        x: -200.0,
        y: 200.0,
    };
    let mut ball = Circle::new(screen_width()/2.0, screen_height()/2.0, BALL_RADIUS);
    let mut player = Rect::new(screen_width() * 0.0714, screen_height() * 0.5, PADDLE_WIDTH, PADDLE_HEIGHT);
    let mut computer = Rect::new(screen_width() * 0.928, screen_height() * 0.5, PADDLE_WIDTH, PADDLE_HEIGHT);

    loop {
        let computer_paddle_centre: f32 = computer.y + computer.h/2.0;
        clear_background(BLACK);
        let dt = get_frame_time();

        ball.x += ballv.x * dt;
        ball.y += ballv.y * dt;

        if is_key_down(KeyCode::Up) {
            player.y -= PADDLE_SPEED * dt;
        }
        if is_key_down(KeyCode::Down) {
            player.y += PADDLE_SPEED * dt;
        }

        if comp::comp_position(computer_paddle_centre, ball.y) == -1 {
            computer.y -= COMP_PADDLE_SPEED * dt;
        } else if comp::comp_position(computer_paddle_centre, ball.y) == 1 {
            computer.y += COMP_PADDLE_SPEED * dt;
        }

        player.y = clamp(player.y, PADDLE_WIDTH/2.0, screen_height() - PADDLE_HEIGHT);
        computer.y = clamp(computer.y, PADDLE_WIDTH/2.0, screen_height() - PADDLE_HEIGHT);
        ball.y = clamp(ball.y, BALL_RADIUS, screen_height() - BALL_RADIUS);

        if ball.y <= BALL_RADIUS || ball.y >= screen_height() - BALL_RADIUS {
            ballv.y = -ballv.y;
        }

        if comp::circle_hits_rect(&ball, &player) && ballv.x < 0.0 {
            ball.x = player.x + player.w + ball.r;
            ballv.x = ballv.x.abs() * 1.05;
        }

        if comp::circle_hits_rect(&ball, &computer) && ballv.x > 0.0 {
            ball.x = computer.x - ball.r;
            ballv.x = -ballv.x.abs() * 1.05;
        }

        if ball.x >= screen_width() - BALL_RADIUS {
            player_score += 1;
            ball.x = screen_width()/2.0;
            ball.y = screen_height()/2.0;
            ballv.x = 200.0;
            ballv.y = 200.0;
            player.y = screen_height()/2.0;
            computer.y = screen_height()/2.0;
        }
        else if ball.x <= BALL_RADIUS {
            computer_score += 1;
            ball.x = screen_width()/2.0;
            ball.y = screen_height()/2.0;
            ballv.x = 200.0;
            ballv.y = 200.0;
            player.y = screen_height()/2.0;
            computer.y = screen_height()/2.0;
        }

        draw_rectangle(player.x, player.y, player.w, player.h, BLUE);
        draw_rectangle(computer.x, computer.y, computer.w, computer.h, RED);
        draw_circle(ball.x, ball.y, ball.r, GREEN);
        draw_text(&format!("{}",player_score), screen_width() * 0.25, screen_height() * 0.05, 40.0, PINK);
        draw_text(&format!("{}",computer_score), screen_width() * 0.75, screen_height() * 0.05, 40.0, PINK);
        next_frame().await;
    }
}
