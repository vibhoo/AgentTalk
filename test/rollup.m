#import <Cocoa/Cocoa.h>
#import <assert.h>

void installRollup(NSWindow *chat);

static void doubleClick(NSWindow *window, CGFloat y) {
    for (NSNumber *type in @[@(NSEventTypeLeftMouseDown), @(NSEventTypeLeftMouseUp)]) {
        [NSApp sendEvent:[NSEvent mouseEventWithType:type.integerValue location:NSMakePoint(150, y)
            modifierFlags:0 timestamp:NSProcessInfo.processInfo.systemUptime windowNumber:window.windowNumber
            context:nil eventNumber:1 clickCount:2 pressure:1]];
    }
}

int main(void) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        NSWindow *chat = [[NSWindow alloc] initWithContentRect:NSMakeRect(120, 240, 380, 300)
            styleMask:NSWindowStyleMaskTitled | NSWindowStyleMaskClosable | NSWindowStyleMaskResizable
            backing:NSBackingStoreBuffered defer:NO];
        chat.contentMinSize = NSMakeSize(310, 202);
        [chat orderFront:nil];
        installRollup(chat);
        NSRect before = chat.frame;
        CGFloat bar = NSHeight(before) - NSHeight(chat.contentView.frame);
        doubleClick(chat, NSHeight(before) - 10);
        NSLog(@"Before %@ rolled %@ title height %.1f", NSStringFromRect(before), NSStringFromRect(chat.frame), bar);
        assert(NSHeight(chat.frame) <= bar + 1 && NSMaxY(chat.frame) == NSMaxY(before));
        assert(NSWidth(chat.frame) == NSWidth(before));
        doubleClick(chat, NSHeight(chat.frame) - 10);
        assert(NSEqualRects(chat.frame, before) && chat.contentMinSize.height == 202);
        assert(!chat.contentView.hidden);
    }
}
