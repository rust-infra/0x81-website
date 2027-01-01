import AVFoundation
import Flutter
import MediaPlayer
import UIKit

@main
@objc class AppDelegate: FlutterAppDelegate {
  override func application(
    _ application: UIApplication,
    didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]?
  ) -> Bool {
    return super.application(application, didFinishLaunchingWithOptions: launchOptions)
  }
}

// UIKit requires the scene lifecycle on newer iOS SDK runtimes.
class SceneDelegate: UIResponder, UIWindowSceneDelegate {
  var window: UIWindow?
  var engine: FlutterEngine?

  func scene(
    _ scene: UIScene,
    willConnectTo session: UISceneSession,
    options connectionOptions: UIScene.ConnectionOptions
  ) {
    guard let windowScene = scene as? UIWindowScene else { return }
    let engine = FlutterEngine(name: "main")
    engine.run()
    GeneratedPluginRegistrant.register(with: engine)
    self.engine = engine
    let controller = FlutterViewController(
      engine: engine,
      nibName: nil,
      bundle: nil
    )
    TtsBridge.register(messenger: controller.binaryMessenger)
    PromoBridge.register(messenger: controller.binaryMessenger)
    let window = UIWindow(windowScene: windowScene)
    self.window = window
    window.rootViewController = controller
    (UIApplication.shared.delegate as? AppDelegate)?.window = window
    window.makeKeyAndVisible()
  }
}

/// 把进程启动参数（如 `-promo study`）暴露给 Dart，用于演示录屏。
final class PromoBridge {
  static func register(messenger: FlutterBinaryMessenger) {
    let channel = FlutterMethodChannel(name: "inkspeak/promo", binaryMessenger: messenger)
    channel.setMethodCallHandler { call, result in
      switch call.method {
      case "arguments":
        result(ProcessInfo.processInfo.arguments)
      default:
        result(FlutterMethodNotImplemented)
      }
    }
  }
}

final class TtsBridge: NSObject, AVSpeechSynthesizerDelegate {
  private static var instance: TtsBridge?
  private let synthesizer = AVSpeechSynthesizer()
  private var pending: FlutterResult?
  private var nowPlayingActive = false
  private var pausedByControl = false
  var events: FlutterMethodChannel?

  static func register(messenger: FlutterBinaryMessenger) {
    let bridge = TtsBridge()
    instance = bridge
    let channel = FlutterMethodChannel(name: "inkspeak/tts", binaryMessenger: messenger)
    bridge.events = FlutterMethodChannel(name: "inkspeak/tts_events", binaryMessenger: messenger)
    channel.setMethodCallHandler { [weak bridge] call, result in
      guard let bridge = bridge else {
        result(nil)
        return
      }
      switch call.method {
      case "speak":
        guard let args = call.arguments as? [String: Any],
              let text = args["text"] as? String else {
          result(nil)
          return
        }
        bridge.speak(
          text: text,
          language: args["language"] as? String ?? "en-US",
          rate: args["rate"] as? Double ?? 0.9,
          voiceId: args["voiceId"] as? String,
          nowPlaying: args["nowPlaying"] as? [String: Any],
          result: result
        )
      case "stop":
        bridge.stop(result: result)
      case "clearNowPlaying":
        bridge.clearNowPlaying()
        result(nil)
      case "getVoices":
        result(bridge.getVoices())
      default:
        result(FlutterMethodNotImplemented)
      }
    }
  }

  override init() {
    super.init()
    synthesizer.delegate = self
    configureRemoteCommands()
  }

  private func configureRemoteCommands() {
    let center = MPRemoteCommandCenter.shared()
    center.pauseCommand.isEnabled = true
    center.playCommand.isEnabled = true
    center.togglePlayPauseCommand.isEnabled = true
    center.pauseCommand.addTarget { [weak self] _ in
      self?.handleRemoteControl(paused: true)
      return .success
    }
    center.playCommand.addTarget { [weak self] _ in
      self?.handleRemoteControl(paused: false)
      return .success
    }
    center.togglePlayPauseCommand.addTarget { [weak self] _ in
      guard let self = self else { return .success }
      let nowPaused = self.synthesizer.isPaused
      self.handleRemoteControl(paused: !nowPaused)
      return .success
    }
  }

  private func handleRemoteControl(paused: Bool) {
    if paused {
      if synthesizer.isSpeaking && !synthesizer.isPaused {
        synthesizer.pauseSpeaking(at: .word)
      }
      pausedByControl = true
    } else {
      if synthesizer.isPaused {
        synthesizer.continueSpeaking()
      }
      pausedByControl = false
    }
    updateNowPlayingPlaybackState(paused: paused)
    DispatchQueue.main.async { [weak self] in
      self?.events?.invokeMethod("control", arguments: paused)
    }
  }

  private func updateNowPlayingPlaybackState(paused: Bool) {
    var info = MPNowPlayingInfoCenter.default().nowPlayingInfo ?? [:]
    info[MPNowPlayingInfoPropertyPlaybackRate] = paused ? 0.0 : 1.0
    info[MPNowPlayingInfoPropertyElapsedPlaybackTime] = paused ? 0.0 : 1.0
    MPNowPlayingInfoCenter.default().nowPlayingInfo = info
  }

  private func applyNowPlaying(_ payload: [String: Any]?) {
    guard let payload = payload else { return }
    var info: [String: Any] = [:]
    info[MPMediaItemPropertyTitle] = payload["title"] as? String ?? "InkSpeak"
    info[MPMediaItemPropertyArtist] = payload["artist"] as? String ?? ""
    info[MPMediaItemPropertyAlbumTitle] = payload["albumTitle"] as? String ?? ""
    if let elapsed = payload["elapsedTime"] as? Double {
      info[MPNowPlayingInfoPropertyElapsedPlaybackTime] = elapsed
    }
    if let duration = payload["duration"] as? Double {
      info[MPMediaItemPropertyPlaybackDuration] = duration
    }
    info[MPNowPlayingInfoPropertyPlaybackRate] = 1.0
    MPNowPlayingInfoCenter.default().nowPlayingInfo = info
    nowPlayingActive = true
    DispatchQueue.global(qos: .utility).async { [weak self] in
      guard let self = self, self.nowPlayingActive else { return }
      if let artworkUrl = payload["artworkUrl"] as? String,
         let url = URL(string: artworkUrl),
         let data = try? Data(contentsOf: url),
         let image = UIImage(data: data) {
        let artwork = MPMediaItemArtwork(boundsSize: image.size) { _ in image }
        DispatchQueue.main.async {
          var current = MPNowPlayingInfoCenter.default().nowPlayingInfo ?? [:]
          current[MPMediaItemPropertyArtwork] = artwork
          MPNowPlayingInfoCenter.default().nowPlayingInfo = current
        }
      }
    }
  }

  private func clearNowPlaying() {
    nowPlayingActive = false
    pausedByControl = false
    MPNowPlayingInfoCenter.default().nowPlayingInfo = nil
  }

  private func speak(
    text: String,
    language: String,
    rate: Double,
    voiceId: String?,
    nowPlaying: [String: Any]?,
    result: @escaping FlutterResult
  ) {
    if synthesizer.isSpeaking {
      synthesizer.stopSpeaking(at: .immediate)
    }
    if let pending = pending {
      pending(nil)
      self.pending = nil
    }
    try? AVAudioSession.sharedInstance().setCategory(.playback, mode: .spokenAudio)
    try? AVAudioSession.sharedInstance().setActive(true)
    applyNowPlaying(nowPlaying)

    let utterance = AVSpeechUtterance(string: text)
    if let voiceId = voiceId, !voiceId.isEmpty,
       let voice = AVSpeechSynthesisVoice(identifier: voiceId) {
      utterance.voice = voice
    } else if let voice = AVSpeechSynthesisVoice(language: language) {
      utterance.voice = voice
    }
    utterance.rate = Float(min(max(rate * 0.5, 0.1), 1.0))
    utterance.pitchMultiplier = 1.0
    utterance.volume = 1.0
    pending = result
    synthesizer.speak(utterance)
  }

  private func stop(result: @escaping FlutterResult) {
    if let pending = pending {
      pending(nil)
      self.pending = nil
    }
    if synthesizer.isSpeaking {
      synthesizer.stopSpeaking(at: .immediate)
    }
    result(nil)
  }

  private func getVoices() -> [[String: String]] {
    return AVSpeechSynthesisVoice.speechVoices().map { voice in
      [
        "id": voice.identifier,
        "name": voice.name,
        "language": voice.language,
      ]
    }
  }

  func speechSynthesizer(
    _ synthesizer: AVSpeechSynthesizer,
    didFinish utterance: AVSpeechUtterance
  ) {
    if let pending = pending {
      pending(nil)
      self.pending = nil
    }
  }

  func speechSynthesizer(
    _ synthesizer: AVSpeechSynthesizer,
    didCancel utterance: AVSpeechUtterance
  ) {
    if let pending = pending {
      pending(nil)
      self.pending = nil
    }
  }
}
