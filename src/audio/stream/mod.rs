pub mod audio;
pub mod static_nbs;

#[derive(Debug, Clone, Copy)]
pub enum NbsEvent<T> {
    NotePlay(T),
    TempoChange(f32),
    NoOp,
    /// This event indicates that all events that occur at this tick have been processed, and it is necessary to advance the time until the next tick.
    TickAdvance,
    EndOfStream,
}

impl<T> NbsEvent<T> {
    pub fn map_note<U, F>(self, f: F) -> NbsEvent<U>
    where
        F: FnOnce(T) -> U,
    {
        match self {
            NbsEvent::NotePlay(note) => NbsEvent::NotePlay(f(note)),
            NbsEvent::TempoChange(tempo) => NbsEvent::TempoChange(tempo),
            NbsEvent::NoOp => NbsEvent::NoOp,
            NbsEvent::TickAdvance => NbsEvent::TickAdvance,
            NbsEvent::EndOfStream => NbsEvent::EndOfStream,
        }
    }

    pub fn and_then_note<U, F>(self, f: F) -> NbsEvent<U>
    where
        F: FnOnce(T) -> Option<U>,
    {
        match self {
            NbsEvent::NotePlay(note) => match f(note) {
                Some(new_note) => NbsEvent::NotePlay(new_note),
                None => NbsEvent::NoOp,
            },
            NbsEvent::TempoChange(tempo) => NbsEvent::TempoChange(tempo),
            NbsEvent::NoOp => NbsEvent::NoOp,
            NbsEvent::TickAdvance => NbsEvent::TickAdvance,
            NbsEvent::EndOfStream => NbsEvent::EndOfStream,
        }
    }
}

pub trait NbsEventSource {
    type Item;

    fn next_event(&mut self) -> NbsEvent<Self::Item>;

    fn pipe<Transform>(self, transform: Transform) -> Piped<Self, Transform>
    where
        Self: Sized,
        Transform: NbsEventTransform<Input = Self::Item>,
    {
        Piped {
            source: self,
            transform,
        }
    }
}

pub trait NbsEventTransform {
    type Input;
    type Output;

    fn process_event(&mut self, event: NbsEvent<Self::Input>) -> NbsEvent<Self::Output>;
}

pub struct Piped<Source, Transform> {
    source: Source,
    transform: Transform,
}

impl<Source: NbsEventSource<Item = Transform::Input>, Transform: NbsEventTransform> NbsEventSource
    for Piped<Source, Transform>
{
    type Item = Transform::Output;

    fn next_event(&mut self) -> NbsEvent<Transform::Output> {
        let event = self.source.next_event();
        self.transform.process_event(event)
    }
}
