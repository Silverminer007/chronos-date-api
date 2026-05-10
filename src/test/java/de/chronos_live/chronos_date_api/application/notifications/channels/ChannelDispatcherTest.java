package de.chronos_live.chronos_date_api.application.notifications.channels;

import de.chronos_live.chronos_date_api.application.notifications.templates.RenderedContent;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.extension.ExtendWith;
import org.mockito.InjectMocks;
import org.mockito.Mock;
import org.mockito.junit.jupiter.MockitoExtension;

import java.util.EnumMap;

import static org.mockito.ArgumentMatchers.any;
import static org.mockito.ArgumentMatchers.anyLong;
import static org.mockito.Mockito.never;
import static org.mockito.Mockito.verify;

@ExtendWith(MockitoExtension.class)
class ChannelDispatcherTest {

    @Mock WebPushService webPushService;

    @InjectMocks
    ChannelDispatcher dispatcher;

    private RenderedContent contentWithPush(PushContent push) {
        var map = new EnumMap<NotificationChannel, Object>(NotificationChannel.class);
        map.put(NotificationChannel.PUSH, push);
        return new RenderedContent(map);
    }

    private RenderedContent contentWithoutPush() {
        return new RenderedContent(new EnumMap<>(NotificationChannel.class));
    }

    private PushContent push() {
        var p = new PushContent();
        p.setTitle("title");
        p.setBody("body");
        return p;
    }

    // ── dispatch(userId, content) ─────────────────────────────────────

    @Test
    void dispatch_userId_sendsPushWhenPushContentPresent() {
        var push = push();
        dispatcher.dispatch(100L, contentWithPush(push));
        verify(webPushService).send(100L, push);
    }

    @Test
    void dispatch_userId_doesNotSendWhenNoPushContent() {
        dispatcher.dispatch(100L, contentWithoutPush());
        verify(webPushService, never()).send(anyLong(), any());
    }

    // ── dispatch(channel, userId, content) ────────────────────────────

    @Test
    void dispatch_withChannel_PUSH_sendsPushWhenPresent() {
        var push = push();
        dispatcher.dispatch(NotificationChannel.PUSH, 100L, contentWithPush(push));
        verify(webPushService).send(100L, push);
    }

    @Test
    void dispatch_withChannel_PUSH_doesNotSendWhenAbsent() {
        dispatcher.dispatch(NotificationChannel.PUSH, 100L, contentWithoutPush());
        verify(webPushService, never()).send(anyLong(), any());
    }
}
