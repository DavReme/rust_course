const TOUCHDOWN_POINTS: i8 = 6;

fn main() {
    let season: &str = "spring";
    let mut points_scored: i8 = 28;

    points_scored = 35;
    let event_time: &str = "06:00";
    let event_time: i8 = 6;

    println!("In the {season} season, we started the games at {event_time}am. 
    Our team made {0} point in the last game. The touchdown points in total was {1}."
    , points_scored, TOUCHDOWN_POINTS);

    #[allow(unused_variables)]
    let favorite_beverage: &str = "Coffe";
}
