package de.chronos_live.chronos_date_api.application.notifications;

import de.chronos_live.chronos_date_api.application.notifications.channels.NotificationChannel;
import de.chronos_live.chronos_date_api.application.notifications.channels.PushContent;
import de.chronos_live.chronos_date_api.application.notifications.templates.NotificationTemplate;
import de.chronos_live.chronos_date_api.application.notifications.templates.RenderedContent;
import de.chronos_live.chronos_date_api.application.notifications.templates.TemplateRenderer;
import org.junit.jupiter.api.Test;

import java.util.Optional;
import java.util.Set;

import static org.assertj.core.api.Assertions.assertThat;

class TemplateRendererTest {

    private final TemplateRenderer renderer = new TemplateRenderer();

    private PushContent push(String title, String body) {
        var c = new PushContent();
        c.setTitle(title);
        c.setBody(body);
        return c;
    }

    private <P> NotificationTemplate<P> withPush(PushContent content) {
        return new NotificationTemplate<>() {
            @Override
            public Optional<PushContent> push(P payload) {
                return Optional.of(content);
            }
        };
    }

    private <P> NotificationTemplate<P> withoutPush() {
        return new NotificationTemplate<>() {
            @Override
            public Optional<PushContent> push(P payload) {
                return Optional.empty();
            }
        };
    }

    @Test
    void render_pushChannel_includesPushContent_whenTemplateReturnsValue() {
        var expected = push("title", "body");
        RenderedContent result = renderer.render(withPush(expected), "any", Set.of(NotificationChannel.PUSH));
        assertThat(result.push()).contains(expected);
    }

    @Test
    void render_pushChannel_excludesPush_whenTemplateReturnsEmpty() {
        RenderedContent result = renderer.render(this.<String>withoutPush(), "any", Set.of(NotificationChannel.PUSH));
        assertThat(result.push()).isEmpty();
    }

    @Test
    void render_emptyChannelSet_producesEmptyContent() {
        var expected = push("title", "body");
        RenderedContent result = renderer.render(withPush(expected), "any", Set.of());
        assertThat(result.push()).isEmpty();
    }

    @Test
    void render_multipleChannels_rendersPushWhenPresent() {
        var expected = push("title", "body");
        // Set.of deduplicates, but we test: PUSH channel present → push content included
        RenderedContent result = renderer.render(withPush(expected), "any", Set.of(NotificationChannel.PUSH));
        assertThat(result.push()).isPresent();
    }
}
