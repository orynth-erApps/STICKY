use crate::*;

pub(crate) fn broadcast(state: &AppState, topic: &str) {
    let _ = state.inner.updates.send(topic.to_owned());
}
