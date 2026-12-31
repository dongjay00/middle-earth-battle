import AVFoundation
import UIKit

/// Effects and music. Everything is decoded ahead of time, away from the main thread, so that a sound never costs a frame.
final class Sound {
    // the order of Sfx and Mood in crates/app/src/out.rs
    private static let effects = ["click", "draw", "play", "summon", "spell", "whoosh", "hit", "bigHit", "block", "heal", "death", "buff",
                                  "fire", "shadow", "arrow", "horn", "corruption", "victory", "defeat", "page"]
    private static let songs = [("music_calm", Float(0.85)), ("music_battle", Float(0.7))]

    private let engine = AVAudioEngine()
    private let voices = (0..<12).map { _ in AVAudioPlayerNode() }
    private let band = AVAudioPlayerNode()
    private let queue = DispatchQueue(label: "sound", qos: .userInitiated)
    // used on the queue only
    private var buffers: [AVAudioPCMBuffer?] = []
    private var next = 0
    private var mood = -1
    private var active = true

    init() {
        queue.async { [self] in
            // plays along with the user's own music and obeys the silent switch
            try? AVAudioSession.sharedInstance().setCategory(.ambient)
            buffers = (Self.effects + Self.songs.map(\.0)).map(Self.load)
            guard let format = buffers.compactMap({ $0?.format }).first else { return }
            for node in voices + [band] {
                engine.attach(node)
                engine.connect(node, to: engine.mainMixerNode, format: format)
            }
            start()
        }
        // headphones came or went, or a call ended: the engine has stopped
        let center = NotificationCenter.default
        center.addObserver(self, selector: #selector(restart), name: .AVAudioEngineConfigurationChange, object: engine)
        center.addObserver(self, selector: #selector(restart), name: AVAudioSession.interruptionNotification, object: nil)
    }

    private static func load(_ name: String) -> AVAudioPCMBuffer? {
        guard let url = Bundle.main.url(forResource: name, withExtension: "wav", subdirectory: "sfx"),
              let file = try? AVAudioFile(forReading: url),
              let buffer = AVAudioPCMBuffer(pcmFormat: file.processingFormat, frameCapacity: AVAudioFrameCount(file.length)),
              (try? file.read(into: buffer)) != nil else { return nil }
        return buffer
    }

    /// Start the engine if it should be running and is not, and the music with it.
    private func start() {
        guard active, !buffers.isEmpty, !engine.isRunning, (try? engine.start()) != nil else { return }
        playMusic()
    }
    private func playMusic() {
        guard engine.isRunning, Self.songs.indices.contains(mood), let song = buffers[Self.effects.count + mood] else { return }
        band.stop()
        band.volume = Self.songs[mood].1
        band.scheduleBuffer(song, at: nil, options: .loops)
        band.play()
    }

    @objc private func restart() { queue.async { self.start() } }
    func pause() { queue.async { self.active = false; self.engine.stop() } }
    func resume() { queue.async { self.active = true; self.start() } }

    func effect(_ i: Int, _ volume: Float) {
        queue.async { [self] in
            guard engine.isRunning, Self.effects.indices.contains(i), let sound = buffers[i] else { return }
            let voice = voices[next]
            next = (next + 1) % voices.count
            voice.stop()
            voice.volume = volume
            voice.scheduleBuffer(sound)
            voice.play()
        }
    }
    func music(_ m: Int) {
        queue.async { [self] in
            guard m != mood else { return }
            mood = m
            if !buffers.isEmpty { band.stop(); playMusic() } // the last mood is silence
        }
    }
}

final class Haptics {
    private let impacts = [UIImpactFeedbackGenerator.FeedbackStyle.light, .medium, .heavy].map { UIImpactFeedbackGenerator(style: $0) }
    private let notice = UINotificationFeedbackGenerator()

    /// The order of Haptic in crates/app/src/out.rs.
    func play(_ i: Int) {
        if impacts.indices.contains(i) { impacts[i].impactOccurred() } else { notice.notificationOccurred(i == 3 ? .success : .error) }
    }
}
