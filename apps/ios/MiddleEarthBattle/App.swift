import CryptoKit
import Metal
import OSLog
import QuartzCore
import UIKit

private let log = Logger(subsystem: "com.dongjay.middleearthbattle", category: "meb")

/// A thin shell: it owns the Metal layer, the frame clock, touch and sound. Everything on screen is drawn by Rust.
final class GameView: UIView {
    override class var layerClass: AnyClass { CAMetalLayer.self }
    private var native: OpaquePointer?
    private var link: CADisplayLink?
    private var size = CGSize.zero
    private var finger: UITouch?
    private var edges = UIEdgeInsets.zero
    private var frames = 0
    private let sound = Sound()
    private static let data = "meb.data.v2"
    private let haptics = Haptics()

    override init(frame: CGRect) {
        super.init(frame: frame)
        isOpaque = true
        let link = CADisplayLink(target: self, selector: #selector(tick))
        link.preferredFrameRateRange = CAFrameRateRange(minimum: 60, maximum: 120, preferred: 120)
        link.isPaused = true
        link.add(to: .main, forMode: .common)
        self.link = link
        // the GPU may not be used in the background
        let center = NotificationCenter.default
        center.addObserver(self, selector: #selector(sleep), name: UIApplication.willResignActiveNotification, object: nil)
        center.addObserver(self, selector: #selector(wake), name: UIApplication.didBecomeActiveNotification, object: nil)
    }
    required init?(coder: NSCoder) { fatalError() }

    @objc private func sleep() { link?.isPaused = true; sound.pause() }
    @objc private func wake() { link?.isPaused = native == nil; sound.resume() }

    override func safeAreaInsetsDidChange() { super.safeAreaInsetsDidChange(); setNeedsLayout() }

    override func layoutSubviews() {
        super.layoutSubviews()
        let scale = window?.screen.nativeScale ?? traitCollection.displayScale
        contentScaleFactor = scale
        let px = CGSize(width: (bounds.width * scale).rounded(), height: (bounds.height * scale).rounded())
        // the first layout can still be portrait while the scene rotates
        guard px != size || safeAreaInsets != edges, px.width > px.height, px.height > 0 else { return }
        size = px
        edges = safeAreaInsets
        let (left, right) = (Float(edges.left * scale), Float(edges.right * scale))
        (layer as! CAMetalLayer).drawableSize = px
        if let native { meb_resize(native, UInt32(px.width), UInt32(px.height), left, right); return }
        let begin = ProcessInfo.processInfo.arguments.dropFirst().first { !$0.hasPrefix("-") } ?? ""
        native = meb_create(Unmanaged.passUnretained(layer).toOpaque(), UInt32(px.width), UInt32(px.height), left, right, UserDefaults.standard.string(forKey: Self.data) ?? Self.old(), begin, .random(in: 0 ... .max))
        if native == nil { log.error("no GPU device") }
        wake()
        look()
    }

    /// Is there a newer version? It is offered in the menu; without a network nothing happens.
    private func look() {
        let feed = URL(string: "https://api.github.com/repos/dongjay00/middle-earth-battle/releases/latest")!
        URLSession.shared.dataTask(with: feed) { [weak self] data, _, _ in
            guard let data else { return }
            DispatchQueue.main.async { if let native = self?.native { meb_news(native, String(decoding: data, as: UTF8.self)) } }
        }.resume()
    }

    @objc private func tick() {
        guard let native else { return }
        meb_frame(native)
        var (kind, which, volume) = (UInt32(0), UInt32(0), Float(0))
        while meb_poll(native, &kind, &which, &volume) {
            switch kind {
            case 0: sound.effect(Int(which), volume)
            case 1: haptics.play(Int(which))
            case 2: sound.music(Int(which))
            case 3: UserDefaults.standard.set(text(native), forKey: Self.data)
            case 4: if let url = URL(string: text(native)) { UIApplication.shared.open(url) }
            case 5: ask(text(native))
            default: break
            }
        }
        frames += 1
        if frames % 600 == 0 {
            var buf = [CChar](repeating: 0, count: 512)
            meb_report(native, &buf, buf.count)
            log.notice("\(String(cString: buf), privacy: .public)")
        }
    }

    /// What the 1.x app kept (React Native's AsyncStorage), if this is an update of it. It stays where it is.
    /// Short values are in the manifest, long ones in a file named after the MD5 of the key.
    private static func old() -> String {
        let key = "meb.data.v1"
        guard let support = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first, let id = Bundle.main.bundleIdentifier else { return "" }
        let dir = support.appendingPathComponent(id).appendingPathComponent("RCTAsyncLocalStorage_V1")
        guard let d = try? Data(contentsOf: dir.appendingPathComponent("manifest.json")),
              let all = try? JSONSerialization.jsonObject(with: d) as? [String: Any], let v = all[key] else { return "" }
        if let s = v as? String { return s }
        let name = Insecure.MD5.hash(data: Data(key.utf8)).map { String(format: "%02x", $0) }.joined()
        return (try? String(contentsOf: dir.appendingPathComponent(name), encoding: .utf8)) ?? ""
    }
    private func text(_ native: OpaquePointer) -> String {
        var n = 0
        let p = meb_text(native, &n)
        return String(decoding: UnsafeBufferPointer(start: p, count: n), as: UTF8.self)
    }
    private func ask(_ old: String) {
        let alert = UIAlertController(title: "덱 이름", message: nil, preferredStyle: .alert)
        alert.addTextField { $0.text = old; $0.clearButtonMode = .always }
        alert.addAction(UIAlertAction(title: "취소", style: .cancel))
        alert.addAction(UIAlertAction(title: "확인", style: .default) { [weak self, weak alert] _ in
            if let native = self?.native, let name = alert?.textFields?.first?.text { meb_answer(native, name) }
        })
        window?.rootViewController?.present(alert, animated: true)
    }

    // one finger plays; others are ignored
    private func send(_ kind: UInt32, _ touches: Set<UITouch>) {
        guard let native, let t = finger, touches.contains(t) else { return }
        let p = t.location(in: self)
        meb_pointer(native, kind, Float(p.x * contentScaleFactor), Float(p.y * contentScaleFactor))
        if kind >= 2 { finger = nil }
    }
    override func touchesBegan(_ touches: Set<UITouch>, with event: UIEvent?) {
        if finger == nil { finger = touches.first }
        send(0, touches)
    }
    override func touchesMoved(_ touches: Set<UITouch>, with event: UIEvent?) { send(1, touches) }
    override func touchesEnded(_ touches: Set<UITouch>, with event: UIEvent?) { send(2, touches) }
    override func touchesCancelled(_ touches: Set<UITouch>, with event: UIEvent?) { send(3, touches) }
}

final class GameController: UIViewController {
    override func loadView() { view = GameView() }
    override var prefersStatusBarHidden: Bool { true }
    override var prefersHomeIndicatorAutoHidden: Bool { true }
    // cards are dragged up from the bottom edge
    override var preferredScreenEdgesDeferringSystemGestures: UIRectEdge { .all }
    override var supportedInterfaceOrientations: UIInterfaceOrientationMask { .landscape }
}

@main
final class AppDelegate: UIResponder, UIApplicationDelegate {
    func application(_ app: UIApplication, didFinishLaunchingWithOptions options: [UIApplication.LaunchOptionsKey: Any]?) -> Bool {
        app.isIdleTimerDisabled = true
        #if targetEnvironment(simulator)
        allowIndirectCommandProbe()
        #endif
        return true
    }
}

final class SceneDelegate: UIResponder, UIWindowSceneDelegate {
    var window: UIWindow?
    func scene(_ scene: UIScene, willConnectTo session: UISceneSession, options: UIScene.ConnectionOptions) {
        guard let scene = scene as? UIWindowScene else { return }
        let window = UIWindow(windowScene: scene)
        window.rootViewController = GameController()
        window.makeKeyAndVisible()
        self.window = window
    }
}

#if targetEnvironment(simulator)
/// wgpu tries out indirect command buffers when it opens a device. The simulator has none and aborts the app
/// instead of returning nil, so return nil for it; wgpu then does without.
private func allowIndirectCommandProbe() {
    guard let device = MTLCreateSystemDefaultDevice(), let type = object_getClass(device) else { return }
    let name = NSSelectorFromString("newIndirectCommandBufferWithDescriptor:maxCommandCount:options:")
    guard let method = class_getInstanceMethod(type, name) else { return }
    let none: @convention(block) (AnyObject, AnyObject, UInt, UInt) -> AnyObject? = { _, _, _, _ in nil }
    method_setImplementation(method, imp_implementationWithBlock(none))
}
#endif
