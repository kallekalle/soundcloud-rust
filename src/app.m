// Thin native AppKit / WebKit adapter. No command bridge from the remote page.
#import <Cocoa/Cocoa.h>
#import <WebKit/WebKit.h>
extern bool allowed(const char *);
extern void presence(const char *);
// Only empty toolbar space starts a window drag. Native buttons handle their own clicks.
@interface NavigationStrip : NSView
@end
@implementation NavigationStrip
- (BOOL)mouseDownCanMoveWindow { return YES; }
- (void)mouseDown:(NSEvent *)event {
    if (event.clickCount==2) [self.window performZoom:nil];
    else [self.window performWindowDragWithEvent:event];
}
@end

@interface Player : NSObject <NSApplicationDelegate,WKUIDelegate,WKNavigationDelegate,WKScriptMessageHandler,NSWindowDelegate>
@property NSWindow *window;
@property WKWebView *view;
@property NSStatusItem *tray;
@property NSMutableArray *popups;
@property NSString *script,*rules,*track;
@property NSRect original;
@property BOOL mini,discord;
@end
@implementation Player
- (void)show:(id)sender {
    [NSApp activateIgnoringOtherApps:YES];
    [self.window makeKeyAndOrderFront:nil];
}
- (BOOL)applicationShouldHandleReopen:(NSApplication *)app hasVisibleWindows:(BOOL)visible {
    [self show:nil]; return YES;
}
- (BOOL)windowShouldClose:(NSWindow *)sender {
    if(sender==self.window){ [sender orderOut:nil]; return NO; }
    return YES;
}
- (void)windowWillClose:(NSNotification *)n {
    [self.popups removeObject:n.object];
}
- (void)run:(NSString *)js {
    if([@[@"soundcloud.com",@"www.soundcloud.com"] containsObject:self.view.URL.host.lowercaseString])
        [self.view evaluateJavaScript:js completionHandler:nil];
}
- (void)action:(id)sender {
    id<NSValidatedUserInterfaceItem> item=sender;
    switch(item.tag) {
      case 1: [self show:nil];break;
      case 2: [self.window orderOut:nil];break;
      case 3: [self.view goBack];break;
      case 4: [self.view goForward];break;
      case 5: if([self.view.URL.scheme isEqual:@"https"])[self.view reload];else [self home];break;
      case 6: [self run:@"window.scLite?.prev()"];break;
      case 7: [self run:@"window.scLite?.play()"];break;
      case 8: [self run:@"window.scLite?.next()"];break;
      case 9: [self run:@"window.scLite?.genius()"];break;
      case 10: {
        if(self.window.styleMask & NSWindowStyleMaskFullScreen)return;
        self.mini=!self.mini;
        NSRect f=self.window.frame;
        if(self.mini){
            self.original=f;
            f=[self.window frameRectForContentRect:NSMakeRect(f.origin.x,f.origin.y,430,126)];
            f.origin.y=NSMaxY(self.original)-f.size.height;
        }else f=self.original;
        self.window.level=self.mini?NSFloatingWindowLevel:NSNormalWindowLevel;
        self.window.contentMinSize=self.mini?NSMakeSize(380,120):NSMakeSize(800,500);
        [self.window setFrame:f display:YES];
        [self show:nil]; break;
      }
      case 11:
        self.discord=!self.discord;
        [NSUserDefaults.standardUserDefaults setBool:self.discord forKey:@"rpc"];
        presence(self.discord?self.track.UTF8String:"");break;
      case 12:[NSApp terminate:nil];break;
      case 13:[self home];break;
      default:if(item.tag>=100){
        [self run:[NSString stringWithFormat:@"window.scLite?.volume(%ld/100)",(long)item.tag]];
      }
    }
}
- (BOOL)validateMenuItem:(NSMenuItem *)item {
    if(item.tag==10)item.state=self.mini;
    if(item.tag==11)item.state=self.discord;
    return YES;
}
- (void)add:(NSMenu *)m name:(NSString *)s tag:(NSInteger)t key:(NSString *)key {
    NSMenuItem *i=[m addItemWithTitle:s action:@selector(action:) keyEquivalent:key];
    i.tag=t; i.target=self;
}
- (NSMenu *)menu {
    NSMenu *m=[[NSMenu alloc] initWithTitle:@"SoundCloud"];
    NSArray *names=@[@"Show SoundCloud",@"Hide window",@"Back",@"Forward",@"Reload",@"Previous track",@"Play / Pause",@"Next track",@"Search Genius",@"Mini player",@"Discord Rich Presence",@"Quit SoundCloud"];
    NSArray *keys=@[@"0",@"w",@"[",@"]",@"r",@"",@"",@"",@"L",@"M",@"",@"q"];
    for(int i=0;i<12;i++){
        if(i==2||i==5||i==8||i==11)[m addItem:NSMenuItem.separatorItem];
        if(i==2)[self add:m name:@"Home" tag:13 key:@"1"];
        if(i==10){
            NSMenu *v=[[NSMenu alloc] initWithTitle:@"Volume boost"];
            for(int n=100;n<=300;n+=25)[self add:v name:[NSString stringWithFormat:@"%d%%",n] tag:n key:@""];
            [m addItemWithTitle:@"Volume boost" action:nil keyEquivalent:@""].submenu=v;
        }
        [self add:m name:names[i] tag:i+1 key:keys[i]];
    }
    return m;
}
- (void)home {
    [self.view loadRequest:[NSURLRequest requestWithURL:[NSURL URLWithString:@"https://soundcloud.com/"]]];
}
- (void)installNavigation {
    NSWindow *window=self.window;
    window.titleVisibility=NSWindowTitleHidden;
    window.titlebarAppearsTransparent=YES;
    window.titlebarSeparatorStyle=NSTitlebarSeparatorStyleNone;
    window.backgroundColor=[NSColor colorWithSRGBRed:18./255 green:18./255 blue:18./255 alpha:1];
    NSView *root=window.contentView;
    CGFloat width=NSWidth(root.bounds), height=NSHeight(root.bounds);
    NavigationStrip *strip=[[NavigationStrip alloc] initWithFrame:NSMakeRect(0,height-40,width,40)];
    strip.autoresizingMask=NSViewWidthSizable|NSViewMinYMargin;
    [root addSubview:strip];
    NSArray *names=@[@"refreshbutton",@"forwardbutton",@"backbutton",@"genius2"];
    NSArray *labels=@[@"Reload",@"Forward",@"Back",@"Search Genius"];
    NSInteger tags[]={5,4,3,9};
    CGFloat right=width-9;
    for(NSUInteger i=0;i<names.count;i++){
        NSURL *url=[NSBundle.mainBundle URLForResource:names[i] withExtension:@"png"];
        NSImage *img=[[NSImage alloc] initWithContentsOfURL:url];
        img.size=i==3?NSMakeSize(89,20):NSMakeSize(21,21);
        CGFloat w=i==3?124:58;
        NSButton *btn=[NSButton buttonWithImage:img target:self action:@selector(action:)];
        btn.frame=NSMakeRect(right-w,0,w,38);
        btn.tag=tags[i]; btn.bordered=NO;
        btn.imageScaling=NSImageScaleNone;
        btn.toolTip=labels[i]; [btn setAccessibilityLabel:labels[i]];
        btn.autoresizingMask=NSViewMinXMargin;
        [strip addSubview:btn];
        right-=w;
    }
    self.view.frame=NSMakeRect(0,0,width,height-40);
    self.view.autoresizingMask=NSViewWidthSizable|NSViewHeightSizable;
    [root addSubview:self.view];
    [window makeFirstResponder:self.view];
}
- (void)applicationDidFinishLaunching:(NSNotification *)note {
    self.popups=[NSMutableArray new];self.track=@"";
    self.discord=[NSUserDefaults.standardUserDefaults boolForKey:@"rpc"];
    NSMenu *main=[NSMenu new];
    [main addItemWithTitle:@"SoundCloud" action:nil keyEquivalent:@""].submenu=[self menu];
    NSMenu *edit=[[NSMenu alloc]initWithTitle:@"Edit"];
    NSArray *commands=@[@"undo:",@"cut:",@"copy:",@"paste:",@"selectAll:"];
    int index=0;
    for(NSString *key in @[@"z",@"x",@"c",@"v",@"a"]){
        NSString *sel=commands[index++];
        [edit addItemWithTitle:[sel substringToIndex:sel.length-1].capitalizedString action:NSSelectorFromString(sel) keyEquivalent:key];
    }
    [main addItemWithTitle:@"Edit" action:nil keyEquivalent:@""].submenu=edit;
    NSApp.mainMenu=main;
    self.tray=[NSStatusBar.systemStatusBar statusItemWithLength:NSSquareStatusItemLength];
    self.tray.button.image=[NSImage imageWithSystemSymbolName:@"waveform" accessibilityDescription:@"SoundCloud"];
    self.tray.menu=[self menu];
    self.window=[[NSWindow alloc] initWithContentRect:NSMakeRect(0,0,1200,800) styleMask:(NSWindowStyleMaskTitled|NSWindowStyleMaskClosable|NSWindowStyleMaskMiniaturizable|NSWindowStyleMaskResizable|NSWindowStyleMaskFullSizeContentView) backing:NSBackingStoreBuffered defer:NO];
    self.window.releasedWhenClosed=NO;self.window.delegate=self;
    self.window.title=@"SoundCloud"; self.window.contentMinSize=NSMakeSize(800,500);
    self.window.appearance=[NSAppearance appearanceNamed:NSAppearanceNameDarkAqua];
    [self.window center];
    WKWebViewConfiguration *config=[WKWebViewConfiguration new];
    config.mediaTypesRequiringUserActionForPlayback=WKAudiovisualMediaTypeNone;
    config.preferences.javaScriptCanOpenWindowsAutomatically=YES;
    [config.userContentController addScriptMessageHandler:self name:@"track"];
    [config.userContentController addUserScript:[[WKUserScript alloc]initWithSource:self.script injectionTime:WKUserScriptInjectionTimeAtDocumentStart forMainFrameOnly:YES]];
    [WKContentRuleListStore.defaultStore compileContentRuleListForIdentifier:@"SCLite1" encodedContentRuleList:self.rules completionHandler:^(WKContentRuleList *rules,NSError *error){
        if(!rules){NSLog(@"Filter error: %@",error);[NSApp presentError:error];[NSApp terminate:nil];return;}
        [config.userContentController addContentRuleList:rules];
        self.view=[[WKWebView alloc]initWithFrame:self.window.contentView.bounds configuration:config];
        self.view.UIDelegate=self;self.view.navigationDelegate=self;self.view.allowsBackForwardNavigationGestures=YES;
        [self installNavigation];
        [self show:nil];[self home];
    }];
}
- (void)userContentController:(WKUserContentController *)ctl didReceiveScriptMessage:(WKScriptMessage *)m {
    if(m.webView!=self.view || !m.frameInfo.mainFrame || ![m.body isKindOfClass:NSString.class] || [m.body length]>512)return;
    if(![@[@"soundcloud.com",@"www.soundcloud.com"] containsObject:m.frameInfo.securityOrigin.host])return;
    self.track=m.body;
    if(self.discord)presence(self.track.UTF8String);
}
- (void)webView:(WKWebView *)w decidePolicyForNavigationAction:(WKNavigationAction *)a decisionHandler:(void (^)(WKNavigationActionPolicy))reply {
    NSURL *url=a.request.URL;
    if(!a.targetFrame.mainFrame || [url.absoluteString isEqual:@"about:blank"] ||
       ([url.scheme isEqual:@"https"]&&allowed(url.host.lowercaseString.UTF8String))) {
        reply(WKNavigationActionPolicyAllow);return;
    }
    if([url.scheme isEqual:@"https"]&&a.navigationType==WKNavigationTypeLinkActivated)
        [NSWorkspace.sharedWorkspace openURL:url];
    reply(WKNavigationActionPolicyCancel);
}
- (WKWebView *)webView:(WKWebView *)sender createWebViewWithConfiguration:(WKWebViewConfiguration *)cfg forNavigationAction:(WKNavigationAction *)a windowFeatures:(WKWindowFeatures *)features {
    NSURL *u=a.request.URL;
    if([u.scheme isEqual:@"https"]&&!allowed(u.host.lowercaseString.UTF8String)){
        if(a.navigationType==WKNavigationTypeLinkActivated || [u.host isEqual:@"genius.com"])
            [NSWorkspace.sharedWorkspace openURL:u];
        return nil;
    }
    if(self.popups.count>=2)return nil;
    NSWindow *p=[[NSWindow alloc]initWithContentRect:NSMakeRect(0,0,540,680) styleMask:15 backing:NSBackingStoreBuffered defer:NO];
    p.releasedWhenClosed=NO;p.delegate=self;p.title=@"SoundCloud sign in";
    WKWebView *v=[[WKWebView alloc]initWithFrame:p.contentView.bounds configuration:cfg];
    v.navigationDelegate=self;v.UIDelegate=self;p.contentView=v;
    [self.popups addObject:p];[p center];[p makeKeyAndOrderFront:nil];return v;
}
- (void)webViewDidClose:(WKWebView *)view {if(view!=self.view)[view.window close];}
- (void)webView:(WKWebView *)w didFailProvisionalNavigation:(WKNavigation *)nav withError:(NSError *)error {
    if(error.code==NSURLErrorCancelled||w!=self.view)return;
    [self.view loadHTMLString:@"<body style='background:#121212;color:white;text-align:center;padding:20vh 0;font:16px system-ui'>Connection failed. Press ⌘R to retry.</body>" baseURL:nil];
}
- (void)webView:(WKWebView *)w didFinishNavigation:(WKNavigation *)nav {self.window.title=@"SoundCloud";}
- (void)webViewWebContentProcessDidTerminate:(WKWebView *)w { [w reload]; }
@end
int app_run(const char *script,const char *rules){
    @autoreleasepool {
        if(getenv("SC_CHECK_FILTERS")){
            NSError *err=nil;
            NSArray *items=[NSJSONSerialization JSONObjectWithData:[NSData dataWithBytes:rules length:strlen(rules)] options:0 error:&err];
            if(!items.count)return 1;
            for(NSDictionary *item in items){
                if(![NSRegularExpression regularExpressionWithPattern:item[@"trigger"][@"url-filter"] options:0 error:&err])return 2;
            }
            printf("%lu rules checked\n",(unsigned long)items.count);return 0;
        }
        NSApplication *app=NSApplication.sharedApplication;
        Player *p=[Player new];p.script=@(script);p.rules=@(rules);
        app.delegate=p; [app setActivationPolicy:NSApplicationActivationPolicyRegular];
        [app run];return p?0:1;
    }
}
