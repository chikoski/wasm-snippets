use std::cell::RefCell;

wit_bindgen::generate!({
    world: "counter",
});

use exports::chikoski::wit_example::countable::{Counter, Guest, GuestCounter};

struct HostCounter {
    value: u32,
}

impl HostCounter {
    fn new() -> Self {
        Self { value: 0 }
    }

    fn up(&mut self) {
        self.value += 1;
    }

    fn down(&mut self) {
        self.value = self.value.saturating_sub(1);
    }

    fn value_of(&self) -> u32 {
        self.value
    }
}

struct CounterResource {
    inner: RefCell<HostCounter>,
}

impl GuestCounter for CounterResource {
    fn new() -> Counter {
        Counter::new(Self {
            inner: RefCell::new(HostCounter::new()),
        })
    }

    fn up(&self) {
        self.inner.borrow_mut().up();
    }

    fn down(&self) {
        self.inner.borrow_mut().down();
    }

    fn value_of(&self) -> u32 {
        self.inner.borrow().value_of()
    }
}

struct Component;

impl Guest for Component {
    type Counter = CounterResource;
}

export!(Component);
