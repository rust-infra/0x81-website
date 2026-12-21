// Config plugin: adopt the UIKit scene lifecycle so the app can launch on
// iOS 27 SDK runtimes, which reject apps that still start through a bare
// UIWindow from UIApplicationDelegate.
//
// Expo SDK 57's generated AppDelegate still creates UIWindow directly in
// application(_:didFinishLaunchingWithOptions:). This plugin keeps the same
// ExpoReactNativeFactory setup but moves window creation into SceneDelegate.

const { withDangerousMod } = require('@expo/config-plugins');
const fs = require('fs');
const path = require('path');

const MARKER = '// [withSceneLifecycle] UIKit scene lifecycle';

const SCENE_DELEGATE = `
${MARKER}
class SceneDelegate: UIResponder, UIWindowSceneDelegate {
  var window: UIWindow?

  func scene(
    _ scene: UIScene,
    willConnectTo session: UISceneSession,
    options connectionOptions: UIScene.ConnectionOptions
  ) {
    guard let windowScene = scene as? UIWindowScene else { return }
    let window = UIWindow(windowScene: windowScene)
    self.window = window
    AppDelegate.shared?.startReactNative(in: window)
    window.makeKeyAndVisible()
    if let url = connectionOptions.urlContexts.first?.url {
      _ = AppDelegate.shared?.handleOpenURL(url)
    }
    if let userActivity = connectionOptions.userActivities.first {
      _ = AppDelegate.shared?.handleContinue(userActivity)
    }
  }

  func scene(_ scene: UIScene, openURLContexts URLContexts: Set<UIOpenURLContext>) {
    for context in URLContexts {
      _ = AppDelegate.shared?.handleOpenURL(context.url)
    }
  }

  func scene(_ scene: UIScene, continue userActivity: NSUserActivity) {
    _ = AppDelegate.shared?.handleContinue(userActivity)
  }
}

`;

function injectSceneLifecycle(contents) {
  if (contents.includes(MARKER)) {
    return contents;
  }

  let next = contents;

  next = next.replace(
    '@main\nclass AppDelegate: ExpoAppDelegate {\n  var window: UIWindow?',
    '@main\nclass AppDelegate: ExpoAppDelegate {\n  static weak var shared: AppDelegate?\n  var window: UIWindow?\n  private var pendingLaunchOptions: [UIApplication.LaunchOptionsKey: Any]?'
  );

  next = next.replace(
    `    reactNativeDelegate = delegate
    reactNativeFactory = factory

#if os(iOS) || os(tvOS)
    window = UIWindow(frame: UIScreen.main.bounds)
    factory.startReactNative(
      withModuleName: "main",
      in: window,
      launchOptions: launchOptions)
#endif

    return super.application(application, didFinishLaunchingWithOptions: launchOptions)`,
    `    reactNativeDelegate = delegate
    reactNativeFactory = factory
    Self.shared = self
    pendingLaunchOptions = launchOptions

    return super.application(application, didFinishLaunchingWithOptions: launchOptions)`
  );

  next = next.replace(
    `  // Universal Links
  public override func application(
    _ application: UIApplication,
    continue userActivity: NSUserActivity,
    restorationHandler: @escaping ([UIUserActivityRestoring]?) -> Void
  ) -> Bool {
    let result = RCTLinkingManager.application(application, continue: userActivity, restorationHandler: restorationHandler)
    return super.application(application, continue: userActivity, restorationHandler: restorationHandler) || result
  }
}

class ReactNativeDelegate: ExpoReactNativeFactoryDelegate {`,
    `  // Universal Links
  public override func application(
    _ application: UIApplication,
    continue userActivity: NSUserActivity,
    restorationHandler: @escaping ([UIUserActivityRestoring]?) -> Void
  ) -> Bool {
    let result = RCTLinkingManager.application(application, continue: userActivity, restorationHandler: restorationHandler)
    return super.application(application, continue: userActivity, restorationHandler: restorationHandler) || result
  }

  func startReactNative(in window: UIWindow) {
    self.window = window
    reactNativeFactory?.startReactNative(
      withModuleName: "main",
      in: window,
      launchOptions: pendingLaunchOptions)
  }

  func handleOpenURL(_ url: URL) -> Bool {
    let options: [UIApplication.OpenURLOptionsKey: Any] = [:]
    return super.application(UIApplication.shared, open: url, options: options)
      || RCTLinkingManager.application(UIApplication.shared, open: url, options: options)
  }

  func handleContinue(_ userActivity: NSUserActivity) -> Bool {
    let restorationHandler: ([UIUserActivityRestoring]?) -> Void = { _ in }
    let result = RCTLinkingManager.application(
      UIApplication.shared,
      continue: userActivity,
      restorationHandler: restorationHandler)
    return super.application(
      UIApplication.shared,
      continue: userActivity,
      restorationHandler: restorationHandler) || result
  }
}

${SCENE_DELEGATE}class ReactNativeDelegate: ExpoReactNativeFactoryDelegate {`
  );

  if (next === contents || !next.includes('class SceneDelegate')) {
    throw new Error(
      'withSceneLifecycle: could not patch AppDelegate.swift; template changed'
    );
  }

  return next;
}

module.exports = function withSceneLifecycle(config) {
  return withDangerousMod(config, [
    'ios',
    async (config) => {
      const appDelegatePath = path.join(
        config.modRequest.platformProjectRoot,
        'Rehearse',
        'AppDelegate.swift'
      );
      const contents = fs.readFileSync(appDelegatePath, 'utf8');
      fs.writeFileSync(appDelegatePath, injectSceneLifecycle(contents));
      return config;
    },
  ]);
};

module.exports.injectSceneLifecycle = injectSceneLifecycle;
