// Generates InkSpeak app icons for iOS, Android and Web from the Cozy
// Diorama podcast cover artwork.
//
// Usage (from `inkspeak-app/`):
//   xcrun swift tool/gen_icons.swift
//
// Source: assets/podcast/podcast-cover.png (1024x1024, coral fox with
// headphones + waveform on warm paper). The source has a soft border; we
// crop it slightly so the card fills the icon canvas.

import CoreGraphics
import Foundation
import ImageIO
import UniformTypeIdentifiers

let fm = FileManager.default
let root = URL(fileURLWithPath: fm.currentDirectoryPath)
let sourceURL = root.appendingPathComponent("assets/podcast/podcast-cover.png")

guard let sourceData = CGImageSourceCreateWithURL(sourceURL as CFURL, nil),
      let sourceImage = CGImageSourceCreateImageAtIndex(sourceData, 0, nil) else {
  fatalError("cannot read \(sourceURL.path)")
}

let srgb = CGColorSpace(name: CGColorSpace.sRGB)!
let paper = CGColor(red: 0xF7 / 255.0, green: 0xF3 / 255.0, blue: 0xEA / 255.0, alpha: 1)

func render(
  pixels: Int,
  cropInset: CGFloat = 0,
  contentScale: CGFloat = 1,
  opaque: Bool = true,
  transparent: Bool = false
) -> CGImage {
  let alphaInfo: CGImageAlphaInfo = (opaque && !transparent) ? .noneSkipLast : .premultipliedLast
  guard let ctx = CGContext(
    data: nil,
    width: pixels,
    height: pixels,
    bitsPerComponent: 8,
    bytesPerRow: 0,
    space: srgb,
    bitmapInfo: alphaInfo.rawValue
  ) else { fatalError("context failed") }

  if !transparent {
    ctx.setFillColor(paper)
    ctx.fill(CGRect(x: 0, y: 0, width: pixels, height: pixels))
  }

  let w = CGFloat(sourceImage.width)
  let h = CGFloat(sourceImage.height)
  let crop = CGRect(x: cropInset, y: cropInset, width: w - cropInset * 2, height: h - cropInset * 2)
  guard let cropped = sourceImage.cropping(to: crop) else { fatalError("crop failed") }

  let side = CGFloat(pixels) * contentScale
  let origin = (CGFloat(pixels) - side) / 2
  ctx.interpolationQuality = .high
  ctx.draw(cropped, in: CGRect(x: origin, y: origin, width: side, height: side))
  guard let out = ctx.makeImage() else { fatalError("render failed") }
  return out
}

func writePNG(_ image: CGImage, to url: URL) {
  try? fm.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
  guard let dest = CGImageDestinationCreateWithURL(
    url as CFURL, UTType.png.identifier as CFString, 1, nil
  ) else { fatalError("cannot write \(url.path)") }
  CGImageDestinationAddImage(dest, image, nil)
  guard CGImageDestinationFinalize(dest) else { fatalError("finalize failed \(url.path)") }
  let relative = url.path.replacingOccurrences(of: root.path + "/", with: "")
  print("wrote \(relative)")
}

// 1) iOS AppIcon set (no alpha; flattened on warm paper).
let iosDir = root.appendingPathComponent("ios/Runner/Assets.xcassets/AppIcon.appiconset")
let iosFiles = try fm.contentsOfDirectory(atPath: iosDir.path).filter { $0.hasSuffix(".png") }
let regex = try NSRegularExpression(pattern: #"Icon-App-([0-9.]+)x\1(?:@([0-9]+)x)?\.png$"#)
for file in iosFiles.sorted() {
  let range = NSRange(file.startIndex..<file.endIndex, in: file)
  guard let match = regex.firstMatch(in: file, range: range) else {
    print("skip \(file)")
    continue
  }
  let base = Double((file as NSString).substring(with: match.range(at: 1)))!
  let scale = match.range(at: 2).location == NSNotFound
    ? 1.0 : Double((file as NSString).substring(with: match.range(at: 2)))!
  let px = Int((base * scale).rounded())
  writePNG(render(pixels: px, cropInset: 48), to: iosDir.appendingPathComponent(file))
}

// 2) Android legacy mipmaps (48dp base) and adaptive foreground (108dp, safe
//    zone ~66dp -> content scaled to 72% on transparent background).
let android = root.appendingPathComponent("android/app/src/main/res")
let densities: [(String, Int, Int)] = [
  ("mdpi", 48, 108),
  ("hdpi", 72, 162),
  ("xhdpi", 96, 216),
  ("xxhdpi", 144, 324),
  ("xxxhdpi", 192, 432),
]
for (name, legacyPx, fgPx) in densities {
  let dir = android.appendingPathComponent("mipmap-\(name)")
  writePNG(render(pixels: legacyPx, cropInset: 40), to: dir.appendingPathComponent("ic_launcher.png"))
  writePNG(
    render(pixels: fgPx, cropInset: 48, contentScale: 0.72, opaque: false, transparent: true),
    to: dir.appendingPathComponent("ic_launcher_foreground.png")
  )
}

// 3) Web icons.
let web = root.appendingPathComponent("web")
writePNG(render(pixels: 64, cropInset: 40), to: web.appendingPathComponent("favicon.png"))
writePNG(render(pixels: 192, cropInset: 40), to: web.appendingPathComponent("icons/Icon-192.png"))
writePNG(render(pixels: 512, cropInset: 40), to: web.appendingPathComponent("icons/Icon-512.png"))
writePNG(
  render(pixels: 192, cropInset: 48, contentScale: 0.78),
  to: web.appendingPathComponent("icons/Icon-maskable-192.png")
)
writePNG(
  render(pixels: 512, cropInset: 48, contentScale: 0.78),
  to: web.appendingPathComponent("icons/Icon-maskable-512.png")
)
print("done")
