#import <Cocoa/Cocoa.h>

void installRollup(NSWindow *chat) {
    __weak NSWindow *target = chat;
    __block CGFloat savedHeight = 0;
    __block NSSize minimum, maximum;
    __block BOOL consumeUp = NO;
    __block __weak NSResponder *focus;

    [NSEvent addLocalMonitorForEventsMatchingMask:NSEventMaskLeftMouseDown | NSEventMaskLeftMouseUp
        handler:^NSEvent *(NSEvent *event) {
        NSWindow *window = target;
        if (!window || event.window != window) return event;
        if (event.type == NSEventTypeLeftMouseUp) {
            BOOL handled = consumeUp;
            consumeUp = NO;
            return handled ? nil : event;
        }
        consumeUp = NO;
        NSPoint point = event.locationInWindow;
        if (event.clickCount != 2 || point.y < NSMaxY(window.contentLayoutRect) ||
            (window.styleMask & NSWindowStyleMaskFullScreen)) return event;
        for (NSWindowButton button = NSWindowCloseButton; button <= NSWindowZoomButton; button++) {
            NSButton *control = [window standardWindowButton:button];
            if (NSPointInRect(point, [control convertRect:control.bounds toView:nil])) return event;
        }

        consumeUp = YES;
        NSRect frame = window.frame;
        CGFloat top = NSMaxY(frame);
        if (!savedHeight) {
            savedHeight = NSHeight(frame);
            minimum = window.contentMinSize;
            maximum = window.contentMaxSize;
            focus = window.firstResponder;
            [window makeFirstResponder:nil];
            window.contentView.hidden = YES;
            window.contentMinSize = NSMakeSize(minimum.width, 1);
            window.contentMaxSize = NSMakeSize(maximum.width, 1);
            frame.size.height -= NSHeight(window.contentLayoutRect) - 1;
        } else {
            window.contentMaxSize = maximum;
            window.contentMinSize = minimum;
            frame.size.height = savedHeight;
            savedHeight = 0;
        }
        frame.origin.y = top - NSHeight(frame);
        [window setFrame:frame display:YES];
        if (!savedHeight) {
            window.contentView.hidden = NO;
            [window makeFirstResponder:focus];
        }
        return nil;
    }];
}
