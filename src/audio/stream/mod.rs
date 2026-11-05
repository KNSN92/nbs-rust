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
