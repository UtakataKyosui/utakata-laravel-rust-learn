use laravel::event::Event;

#[derive(Event)]
pub struct ExampleEvent {
    pub id: u64,
}

#[derive(Event)]
#[event(broadcast(private = "chat"))]
pub struct MessageSent {
    pub message_id: u64,
}
