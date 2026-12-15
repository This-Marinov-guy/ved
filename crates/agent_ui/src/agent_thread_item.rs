use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, SharedString, Subscription,
    Window,
};
use project::Project;
use ui::prelude::*;
use workspace::item::{Item, ItemEvent};

use crate::ConversationView;

/// An agent thread shown as a tab among the editors, the way VS Code's agent
/// extensions open chats in the editor area.
///
/// shortcut: the tab is not restored when the window reopens (the thread stays
/// in the threads history); implement `SerializableItem` if that is needed.
pub struct AgentThreadItem {
    conversation_view: Entity<ConversationView>,
    project: Entity<Project>,
    title: SharedString,
    _subscription: Subscription,
}

impl AgentThreadItem {
    pub fn new(
        conversation_view: Entity<ConversationView>,
        project: Entity<Project>,
        cx: &mut Context<Self>,
    ) -> Self {
        // The thread is renamed after its first message, so the tab follows it.
        // The view notifies on every streamed chunk; only a new title updates the tab.
        let subscription = cx.observe(&conversation_view, |this, conversation_view, cx| {
            let title = conversation_view.read(cx).title(cx);
            if this.title != title {
                this.title = title;
                cx.emit(ItemEvent::UpdateTab);
            }
        });
        Self {
            title: conversation_view.read(cx).title(cx),
            conversation_view,
            project,
            _subscription: subscription,
        }
    }

    pub fn conversation_view(&self) -> &Entity<ConversationView> {
        &self.conversation_view
    }
}

impl EventEmitter<ItemEvent> for AgentThreadItem {}

impl Focusable for AgentThreadItem {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.conversation_view.read(cx).focus_handle(cx)
    }
}

impl Item for AgentThreadItem {
    type Event = ItemEvent;

    fn tab_content_text(&self, _detail: usize, _cx: &App) -> SharedString {
        self.title.clone()
    }

    fn tab_icon(&self, _window: &Window, cx: &App) -> Option<Icon> {
        let agent = self.conversation_view.read(cx).agent_key();
        let custom_icon = self
            .project
            .read(cx)
            .agent_server_store()
            .read(cx)
            .agent_icon(&agent.id());
        match custom_icon {
            Some(icon_path) => Some(Icon::from_external_svg(icon_path)),
            None => agent.icon().map(Icon::new),
        }
    }

    fn show_toolbar(&self) -> bool {
        false
    }

    fn include_in_nav_history() -> bool {
        false
    }

    fn to_item_events(event: &Self::Event, f: &mut dyn FnMut(ItemEvent)) {
        f(*event)
    }
}

impl Render for AgentThreadItem {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(cx.theme().colors().panel_background)
            .child(self.conversation_view.clone())
    }
}
