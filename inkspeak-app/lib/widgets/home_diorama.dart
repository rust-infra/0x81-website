import 'dart:math' as math;
import 'dart:ui' as ui;

import 'package:flutter/material.dart';

import '../core/context_ext.dart';
import '../core/theme.dart';

class HomeDiorama extends StatelessWidget {
  const HomeDiorama({super.key, this.dusk = false});

  final bool dusk;

  @override
  Widget build(BuildContext context) {
    final colors = context.ink;
    return RepaintBoundary(
      child: SizedBox.expand(
        child: CustomPaint(
          painter: _HomeDioramaPainter(colors: colors, dusk: dusk),
        ),
      ),
    );
  }
}

class HomeBackdrop extends StatelessWidget {
  const HomeBackdrop({super.key});

  @override
  Widget build(BuildContext context) {
    final colors = context.ink;
    return IgnorePointer(
      child: RepaintBoundary(
        child: SizedBox.expand(
          child: CustomPaint(
            painter: _HomeBackdropPainter(colors: colors),
          ),
        ),
      ),
    );
  }
}

class HomeBottomFade extends StatelessWidget {
  const HomeBottomFade({super.key, required this.color});

  final Color color;

  @override
  Widget build(BuildContext context) {
    return IgnorePointer(
      child: SizedBox(
        height: 96,
        width: double.infinity,
        child: DecoratedBox(
          decoration: BoxDecoration(
            gradient: LinearGradient(
              begin: Alignment.topCenter,
              end: Alignment.bottomCenter,
              colors: [
                color.withOpacity(0),
                color.withOpacity(0.86),
                color,
              ],
              stops: const [0, 0.72, 1],
            ),
          ),
        ),
      ),
    );
  }
}

class _HomeBackdropPainter extends CustomPainter {
  const _HomeBackdropPainter({required this.colors});

  final InkColors colors;

  @override
  void paint(Canvas canvas, Size size) {
    final rect = Offset.zero & size;
    canvas.drawRect(rect, Paint()..color = colors.paper);

    final peachRadius = math.max(size.width * 0.92, 320.0);
    final peachPaint = Paint()
      ..shader = ui.Gradient.radial(
        Offset(size.width * 0.08, 0),
        peachRadius,
        [
          colors.glowPeach.withOpacity(0.72),
          colors.glowPeach.withOpacity(0),
        ],
      );
    canvas.drawRect(rect, peachPaint);

    final skyRadius = math.max(size.width * 0.82, 300.0);
    final skyPaint = Paint()
      ..shader = ui.Gradient.radial(
        Offset(size.width, size.width * 0.12),
        skyRadius,
        [
          colors.glowSky.withOpacity(0.66),
          colors.glowSky.withOpacity(0),
        ],
      );
    canvas.drawRect(rect, skyPaint);
  }

  @override
  bool shouldRepaint(covariant _HomeBackdropPainter oldDelegate) =>
      oldDelegate.colors != colors;
}

class _HomeDioramaPainter extends CustomPainter {
  const _HomeDioramaPainter({required this.colors, required this.dusk});

  final InkColors colors;
  final bool dusk;

  Paint _fill(Color color, [double opacity = 1]) =>
      Paint()..color = color.withOpacity(opacity);

  Paint _stroke(Color color, double width, [double opacity = 1]) => Paint()
    ..color = color.withOpacity(opacity)
    ..style = PaintingStyle.stroke
    ..strokeWidth = width
    ..strokeCap = StrokeCap.round
    ..strokeJoin = StrokeJoin.round;

  void _ellipse(Canvas canvas, double cx, double cy, double rx, double ry,
      Paint paint) {
    canvas.drawOval(
      Rect.fromCenter(center: Offset(cx, cy), width: rx * 2, height: ry * 2),
      paint,
    );
  }

  void _roundRect(Canvas canvas, double x, double y, double w, double h,
      double radius, Paint paint) {
    canvas.drawRRect(
      RRect.fromRectAndRadius(
        Rect.fromLTWH(x, y, w, h),
        Radius.circular(radius),
      ),
      paint,
    );
  }

  void _rotated(Canvas canvas, double degrees, double cx, double cy,
      VoidCallback draw) {
    canvas.save();
    canvas.translate(cx, cy);
    canvas.rotate(degrees * math.pi / 180);
    canvas.translate(-cx, -cy);
    draw();
    canvas.restore();
  }

  @override
  void paint(Canvas canvas, Size size) {
    canvas.save();
    canvas.clipRect(Offset.zero & size);
    final scale = math.max(size.width / 720, size.height / 360);
    final dx = (size.width - 720 * scale) / 2;
    final dy = (size.height - 360 * scale) / 2;
    canvas.translate(dx, dy);
    canvas.scale(scale);

    _paintBackground(canvas);
    _paintStarlight(canvas);
    _paintFloorShadows(canvas);
    _paintWall(canvas);
    _paintWindow(canvas);
    _paintPicture(canvas);
    _paintShelf(canvas);
    _paintFloor(canvas);
    _paintBeam(canvas);
    _paintRug(canvas);
    _paintStool(canvas);
    _paintPlant(canvas);
    _paintFloorBooks(canvas);
    _paintLamp(canvas);
    _paintMicrophone(canvas);
    _paintSpeechBubbles(canvas);
    _paintDust(canvas);
    _paintOverlays(canvas);

    canvas.restore();
  }

  void _paintBackground(Canvas canvas) {
    final background = Paint()
      ..shader = ui.Gradient.radial(
        const Offset(446, 108),
        480,
        const [
          Color(0xFFFFF9EB),
          Color(0xFFF9E6C8),
          Color(0xFFEFD4AB),
        ],
        const [0.0, 0.46, 1.0],
      );
    canvas.drawRect(const Rect.fromLTWH(0, 0, 720, 360), background);

    final warm = Paint()
      ..shader = ui.Gradient.radial(
        const Offset(610, 48),
        165,
        [
          const Color(0xFFFFE7BD).withOpacity(0.85),
          const Color(0xFFFFE7BD).withOpacity(0),
        ],
      );
    _ellipse(canvas, 610, 48, 165, 140, warm);

    final peach = Paint()
      ..shader = ui.Gradient.radial(
        const Offset(86, 52),
        145,
        [
          const Color(0xFFF7D9C2).withOpacity(0.72),
          const Color(0xFFF7D9C2).withOpacity(0),
        ],
      );
    _ellipse(canvas, 86, 52, 145, 125, peach);
  }

  void _paintStarlight(Canvas canvas) {
    final paint = _fill(const Color(0xFFFFF8E7), 0.55);
    canvas.drawCircle(const Offset(88, 150), 3, paint);
    canvas.drawCircle(const Offset(642, 94), 2.5, paint);
    canvas.drawCircle(const Offset(660, 182), 3.5, paint);
    canvas.drawCircle(const Offset(72, 236), 2, paint);
    final star = Path()
      ..moveTo(112, 88)
      ..lineTo(113.6, 92.4)
      ..lineTo(118, 94)
      ..lineTo(113.6, 95.6)
      ..lineTo(112, 100)
      ..lineTo(110.4, 95.6)
      ..lineTo(106, 94)
      ..lineTo(110.4, 92.4)
      ..close();
    canvas.drawPath(star, paint);
  }

  void _paintFloorShadows(Canvas canvas) {
    _ellipse(canvas, 372, 343, 272, 15, _fill(const Color(0xFF9A6534), 0.18));
    _ellipse(canvas, 372, 340, 232, 11, _fill(const Color(0xFF9A6534), 0.12));
  }

  void _paintWall(Canvas canvas) {
    final wall = RRect.fromRectAndRadius(
      const Rect.fromLTWH(158, 42, 404, 230),
      const Radius.circular(30),
    );
    final wallPaint = Paint()
      ..shader = ui.Gradient.linear(
        const Offset(0, 42),
        const Offset(0, 272),
        const [Color(0xFFFFFAEF), Color(0xFFF6E5C8)],
      );
    canvas.drawRRect(wall, wallPaint);

    final leftShade = Path()
      ..moveTo(158, 72)
      ..cubicTo(158, 55, 171, 42, 188, 42)
      ..lineTo(198, 42)
      ..lineTo(198, 272)
      ..lineTo(188, 272)
      ..cubicTo(171, 272, 158, 259, 158, 242)
      ..close();
    canvas.drawPath(leftShade, _fill(const Color(0xFFECD4AE), 0.5));

    final rightShade = Path()
      ..moveTo(562, 72)
      ..cubicTo(562, 55, 549, 42, 532, 42)
      ..lineTo(522, 42)
      ..lineTo(522, 272)
      ..lineTo(532, 272)
      ..cubicTo(549, 272, 562, 259, 562, 242)
      ..close();
    canvas.drawPath(rightShade, _fill(const Color(0xFFE5C596), 0.45));

    canvas.drawLine(
      const Offset(188, 44),
      const Offset(532, 44),
      _stroke(const Color(0xFFFFF9EC), 5, 0.8),
    );

    final wallStroke = _stroke(const Color(0xFFD7AE79), 3.5, 0.45);
    for (final x in [190.0, 204.0, 218.0, 232.0, 246.0]) {
      canvas.drawLine(Offset(x, 74), Offset(x, 252), wallStroke);
    }
  }

  void _paintWindow(Canvas canvas) {
    final arch = Path()
      ..moveTo(396, 232)
      ..lineTo(396, 116)
      ..arcToPoint(const Offset(524, 116), radius: const Radius.circular(64))
      ..lineTo(524, 232)
      ..close();

    canvas.save();
    canvas.clipPath(arch);
    final sky = Paint()
      ..shader = ui.Gradient.linear(
        const Offset(0, 50),
        const Offset(0, 234),
        const [
          Color(0xFFBBE1F2),
          Color(0xFFE6ECEF),
          Color(0xFFFFE0B2),
          Color(0xFFFFD294),
        ],
        const [0.0, 0.42, 0.76, 1.0],
      );
    canvas.drawRect(const Rect.fromLTWH(396, 50, 128, 184), sky);
    _ellipse(canvas, 474, 126, 34, 34, _fill(const Color(0xFFFFE2A6), 0.3));
    _ellipse(canvas, 474, 126, 23, 23, _fill(const Color(0xFFFFE2A6)));
    final cloudPaint = _fill(const Color(0xFFFFF9EF), 0.9);
    _ellipse(canvas, 430, 138, 23, 9, cloudPaint);
    _ellipse(canvas, 447, 130, 17, 10, cloudPaint);
    _ellipse(canvas, 486, 172, 25, 8, _fill(const Color(0xFFFFF9EF), 0.65));

    final hillBack = Path()
      ..moveTo(396, 202)
      ..cubicTo(422, 176, 446, 188, 464, 174)
      ..cubicTo(484, 158, 504, 168, 524, 184)
      ..lineTo(524, 230)
      ..lineTo(396, 230)
      ..close();
    canvas.drawPath(hillBack, _fill(const Color(0xFFE8D1AA), 0.85));
    final hillFront = Path()
      ..moveTo(396, 224)
      ..cubicTo(428, 204, 458, 212, 482, 200)
      ..cubicTo(500, 190, 510, 196, 524, 204)
      ..lineTo(524, 230)
      ..lineTo(396, 230)
      ..close();
    canvas.drawPath(hillFront, _fill(const Color(0xFFC5D4B4), 0.9));
    canvas.restore();

    canvas.drawPath(arch, _stroke(const Color(0xFFFFF8EA), 8));
    canvas.drawLine(
      const Offset(460, 54),
      const Offset(460, 230),
      _stroke(const Color(0xFFFFF8EA), 5.5),
    );
    canvas.drawLine(
      const Offset(396, 152),
      const Offset(524, 152),
      _stroke(const Color(0xFFFFF8EA), 5.5),
    );
    canvas.drawLine(
      const Offset(382, 240),
      const Offset(538, 240),
      _stroke(const Color(0xFFD3AE7D), 7),
    );

    final curtain = Path()
      ..moveTo(506, 58)
      ..cubicTo(517, 82, 510, 110, 517, 134)
      ..cubicTo(523, 152, 518, 171, 525, 188)
      ..lineTo(545, 185)
      ..lineTo(545, 58)
      ..close();
    canvas.drawPath(curtain, _fill(const Color(0xFFFFF3DE), 0.84));
    final curtainFold = Path()
      ..moveTo(518, 64)
      ..cubicTo(523, 88, 518, 110, 524, 130)
      ..cubicTo(528, 148, 524, 166, 530, 180);
    canvas.drawPath(
      curtainFold,
      _stroke(const Color(0xFFE8D1AE), 2.5, 0.8),
    );
  }

  void _paintPicture(Canvas canvas) {
    _rotated(canvas, -1.2, 240, 104, () {
      final frame = RRect.fromRectAndRadius(
        const Rect.fromLTWH(196, 66, 88, 80),
        const Radius.circular(12),
      );
      canvas.drawRRect(frame, _fill(const Color(0xFFFFFBF2)));
      canvas.drawRRect(frame, _stroke(const Color(0xFFE2C9A5), 2.5));
      _wave(canvas, 92, const Color(0xFFD9573F), 1);
      _wave(canvas, 106, const Color(0xFFE3A154), 0.9);
      _wave(canvas, 120, const Color(0xFF8FAE8E), 0.9);
      canvas.drawCircle(
        const Offset(268, 81),
        5,
        _fill(const Color(0xFFD9573F)),
      );
    });
  }

  void _wave(Canvas canvas, double y, Color color, double opacity) {
    final path = Path()
      ..moveTo(212, y)
      ..cubicTo(223, y - 8, 235, y - 8, 246, y)
      ..cubicTo(257, y + 8, 269, y + 8, 280, y);
    canvas.drawPath(path, _stroke(color, 4, opacity));
  }

  void _paintShelf(Canvas canvas) {
    _roundRect(canvas, 178, 172, 146, 9, 4.5, _fill(const Color(0xFFD4A066)));
    _roundRect(canvas, 190, 142, 13, 30, 3, _fill(const Color(0xFFD9573F)));
    _roundRect(canvas, 206, 134, 15, 38, 3, _fill(const Color(0xFF7FA88B)));
    _roundRect(canvas, 224, 146, 12, 26, 3, _fill(const Color(0xFF7AB3E6)));
    _roundRect(canvas, 240, 138, 16, 34, 3, _fill(const Color(0xFFE6B46B)));
    _rotated(canvas, 8, 264, 160, () {
      _roundRect(canvas, 259, 148, 11, 24, 2.5, _fill(const Color(0xFFC88B7B)));
    });
    _roundRect(canvas, 292, 153, 22, 19, 6, _fill(const Color(0xFFC87552)));
    _rotated(canvas, -18, 301, 141, () {
      _ellipse(canvas, 301, 141, 9, 12, _fill(const Color(0xFF86AB88)));
    });
    _rotated(canvas, 24, 311, 145, () {
      _ellipse(canvas, 311, 145, 8, 11, _fill(const Color(0xFF86AB88)));
    });
    _rotated(canvas, -38, 294, 147, () {
      _ellipse(canvas, 294, 147, 7, 10, _fill(const Color(0xFF86AB88)));
    });
  }

  void _paintFloor(Canvas canvas) {
    final floor = Path()
      ..moveTo(158, 272)
      ..lineTo(562, 272)
      ..lineTo(628, 330)
      ..lineTo(92, 330)
      ..close();
    final floorPaint = Paint()
      ..shader = ui.Gradient.linear(
        const Offset(0, 272),
        const Offset(0, 330),
        const [Color(0xFFF1CB93), Color(0xFFE3AE6E), Color(0xFFD79757)],
        const [0.0, 0.55, 1.0],
      );
    canvas.drawPath(floor, floorPaint);

    final edge = Path()
      ..moveTo(92, 330)
      ..lineTo(628, 330)
      ..lineTo(628, 338)
      ..cubicTo(628, 344, 623, 348, 617, 348)
      ..lineTo(103, 348)
      ..cubicTo(97, 348, 92, 344, 92, 338)
      ..close();
    final edgePaint = Paint()
      ..shader = ui.Gradient.linear(
        const Offset(0, 330),
        const Offset(0, 348),
        const [Color(0xFFBD7F48), Color(0xFF9C6638)],
      );
    canvas.drawPath(edge, edgePaint);

    final plankStroke = _stroke(const Color(0xFFB37A45), 2, 0.26);
    const planks = [
      [210.0, 272.0, 126.0, 330.0],
      [262.0, 272.0, 198.0, 330.0],
      [314.0, 272.0, 286.0, 330.0],
      [366.0, 272.0, 380.0, 330.0],
      [418.0, 272.0, 470.0, 330.0],
      [470.0, 272.0, 542.0, 330.0],
      [522.0, 272.0, 602.0, 330.0],
      [176.0, 293.0, 570.0, 293.0],
      [138.0, 313.0, 594.0, 313.0],
    ];
    for (final line in planks) {
      canvas.drawLine(
        Offset(line[0], line[1]),
        Offset(line[2], line[3]),
        plankStroke,
      );
    }
  }

  void _paintBeam(Canvas canvas) {
    final beam = Path()
      ..moveTo(460, 70)
      ..lineTo(520, 70)
      ..lineTo(640, 330)
      ..lineTo(430, 330)
      ..close();
    final beamPaint = Paint()
      ..shader = ui.Gradient.linear(
        const Offset(460, 70),
        const Offset(640, 330),
        [
          const Color(0xFFFFF6DA).withOpacity(0.85),
          const Color(0xFFFFE8B8).withOpacity(0),
        ],
      )
      ..color = const Color(0xFFFFF6DA).withOpacity(0.34);
    canvas.drawPath(beam, beamPaint);
  }

  void _paintRug(Canvas canvas) {
    final rugPaint = Paint()
      ..shader = ui.Gradient.radial(
        const Offset(283, 297),
        95,
        const [Color(0xFFDEE8CA), Color(0xFFC2D2A6)],
      );
    _ellipse(canvas, 300, 306, 92, 27, rugPaint);
    _ellipse(
      canvas,
      300,
      306,
      64,
      18,
      _stroke(const Color(0xFFF8F1E1), 2.5, 0.85),
    );
    _ellipse(canvas, 300, 306, 38, 10, _fill(const Color(0xFFEBDCC2), 0.5));
  }

  void _paintStool(Canvas canvas) {
    _ellipse(canvas, 266, 324, 32, 8, _fill(const Color(0xFF7E532D), 0.24));
    final legs = _stroke(const Color(0xFFAF7842), 5);
    canvas.drawLine(const Offset(247, 296), const Offset(240, 323), legs);
    canvas.drawLine(const Offset(285, 296), const Offset(292, 323), legs);
    canvas.drawLine(const Offset(263, 301), const Offset(265, 325), legs);
    _ellipse(canvas, 266, 294, 35, 11, _fill(const Color(0xFFE7B575)));
    _ellipse(canvas, 266, 291, 35, 10, _fill(const Color(0xFFF3CB93)));
    _rotated(canvas, -8, 266, 286, () {
      final paper = RRect.fromRectAndRadius(
        const Rect.fromLTWH(248, 279, 37, 13),
        const Radius.circular(3),
      );
      canvas.drawRRect(paper, _fill(const Color(0xFFFFFDF8)));
      canvas.drawRRect(paper, _stroke(const Color(0xFFE2D2BC), 1));
      final ink = _stroke(const Color(0xFFB8A58D), 1.5);
      canvas.drawLine(const Offset(253, 284), const Offset(274, 284), ink);
      canvas.drawLine(const Offset(253, 288), const Offset(267, 288), ink);
    });
  }

  void _paintPlant(Canvas canvas) {
    _ellipse(canvas, 170, 326, 27, 7, _fill(const Color(0xFF7E532D), 0.22));
    final stems = _stroke(const Color(0xFF6F8C6C), 4);
    final leftStem = Path()
      ..moveTo(168, 298)
      ..cubicTo(166, 276, 156, 264, 146, 256);
    final rightStem = Path()
      ..moveTo(174, 298)
      ..cubicTo(178, 274, 190, 264, 202, 258);
    final midStem = Path()
      ..moveTo(170, 296)
      ..cubicTo(170, 274, 172, 258, 170, 244);
    canvas.drawPath(leftStem, stems);
    canvas.drawPath(rightStem, stems);
    canvas.drawPath(midStem, stems);

    final leaf = _fill(const Color(0xFF86AB88));
    _rotated(canvas, -34, 142, 248, () {
      _ellipse(canvas, 142, 248, 15, 10, leaf);
    });
    _rotated(canvas, 32, 203, 251, () {
      _ellipse(canvas, 203, 251, 15, 10, leaf);
    });
    _rotated(canvas, -6, 166, 234, () {
      _ellipse(canvas, 166, 234, 14, 11, _fill(const Color(0xFF9DBE98)));
    });
    _rotated(canvas, -48, 154, 268, () {
      _ellipse(canvas, 154, 268, 13, 9, _fill(const Color(0xFF7C9F80)));
    });
    _rotated(canvas, 44, 190, 271, () {
      _ellipse(canvas, 190, 271, 14, 9, _fill(const Color(0xFF7C9F80)));
    });

    final pot = Path()
      ..moveTo(151, 292)
      ..lineTo(189, 292)
      ..lineTo(183, 323)
      ..cubicTo(182.4, 327, 179, 330, 175, 330)
      ..lineTo(165, 330)
      ..cubicTo(161, 330, 157.6, 327, 157, 323)
      ..close();
    final potPaint = Paint()
      ..shader = ui.Gradient.linear(
        const Offset(151, 290),
        const Offset(190, 332),
        const [Color(0xFFD98F68), Color(0xFFB65F42)],
      );
    canvas.drawPath(pot, potPaint);
    _roundRect(canvas, 148, 288, 44, 10, 5, _fill(const Color(0xFFD78B64)));
  }

  void _paintFloorBooks(Canvas canvas) {
    _rotated(canvas, -3, 484, 305, () {
      _roundRect(canvas, 462, 300, 44, 11, 4, _fill(const Color(0xFFD9573F)));
    });
    _roundRect(canvas, 466, 290, 38, 10, 4, _fill(const Color(0xFF7AB3E6)));
    _roundRect(canvas, 470, 281, 34, 9, 3, _fill(const Color(0xFFE5B263)));
  }

  void _paintLamp(Canvas canvas) {
    _ellipse(canvas, 552, 326, 28, 7, _fill(const Color(0xFF7E532D), 0.24));
    final glow = Paint()
      ..shader = ui.Gradient.radial(
        const Offset(552, 214),
        86,
        [
          const Color(0xFFFFE8B4).withOpacity(0.98),
          const Color(0xFFFFD889).withOpacity(0.55),
          const Color(0xFFFFD889).withOpacity(0),
        ],
        const [0.0, 0.42, 1.0],
      );
    _ellipse(canvas, 552, 214, 86, 86, glow);

    final pole = Path()
      ..moveTo(552, 324)
      ..cubicTo(552, 262, 552, 216, 550, 186);
    canvas.drawPath(pole, _stroke(const Color(0xFFAF7842), 5));
    _ellipse(canvas, 552, 324, 22, 6, _fill(const Color(0xFF9F6C3F)));
    final shade = Path()
      ..moveTo(524, 190)
      ..lineTo(542, 156)
      ..lineTo(562, 156)
      ..lineTo(580, 190)
      ..close();
    final shadePaint = Paint()
      ..shader = ui.Gradient.linear(
        const Offset(524, 156),
        const Offset(580, 190),
        const [Color(0xFFEC8664), Color(0xFFC84E39)],
      );
    canvas.drawPath(shade, shadePaint);
    _ellipse(canvas, 552, 190, 26, 6.5, _fill(const Color(0xFFF4B277)));
    _ellipse(canvas, 552, 192, 13, 4, _fill(const Color(0xFFFFF1CE), 0.92));
  }

  void _paintMicrophone(Canvas canvas) {
    _ellipse(canvas, 390, 326, 34, 9, _fill(const Color(0xFF7E532D), 0.26));
    _ellipse(canvas, 390, 323, 26, 7, _fill(const Color(0xFFA97443)));
    _ellipse(canvas, 390, 320, 24, 6, _fill(const Color(0xFFC08A55)));

    final pole = Path()
      ..moveTo(390, 318)
      ..cubicTo(390, 296, 392, 274, 390, 254);
    canvas.drawPath(pole, _stroke(const Color(0xFF9A6A40), 5));
    final bracket = Path()
      ..moveTo(376, 248)
      ..cubicTo(376, 234, 404, 234, 404, 248);
    canvas.drawPath(bracket, _stroke(const Color(0xFF9A6A40), 5));

    final body = RRect.fromRectAndRadius(
      const Rect.fromLTWH(375, 208, 30, 44),
      const Radius.circular(15),
    );
    final bodyPaint = Paint()
      ..shader = ui.Gradient.linear(
        const Offset(375, 208),
        const Offset(405, 252),
        const [Color(0xFFECBD7E), Color(0xFFB6773E)],
      );
    canvas.drawRRect(body, bodyPaint);
    canvas.drawRRect(body, _stroke(const Color(0xFF9E6836), 2));
    final grille = _stroke(const Color(0xFF8A5A2E), 1.6, 0.55);
    for (final y in [220.0, 227.0, 234.0, 241.0]) {
      canvas.drawLine(Offset(378, y), Offset(402, y), grille);
    }
    _roundRect(
      canvas,
      379,
      210,
      8,
      40,
      4,
      _fill(const Color(0xFFFFF2D8), 0.35),
    );
  }

  void _paintSpeechBubbles(Canvas canvas) {
    canvas.save();
    canvas.translate(310, 64);
    canvas.rotate(-3 * math.pi / 180);
    _bubbleShadow(canvas, 72, 46, 23);
    _roundRect(canvas, 0, 0, 72, 46, 23, _fill(const Color(0xFFFFFDF7), 0.97));
    final tailA = Path()
      ..moveTo(22, 44)
      ..lineTo(16, 57)
      ..lineTo(34, 46)
      ..close();
    canvas.drawPath(tailA, _fill(const Color(0xFFFFFDF7), 0.97));
    canvas.drawCircle(const Offset(24, 23), 4, _fill(const Color(0xFFD9573F)));
    canvas.drawCircle(const Offset(36, 23), 4, _fill(const Color(0xFFE39A52)));
    canvas.drawCircle(const Offset(48, 23), 4, _fill(const Color(0xFF7FA88B)));
    canvas.restore();

    canvas.save();
    canvas.translate(410, 48);
    canvas.rotate(5 * math.pi / 180);
    _bubbleShadow(canvas, 48, 32, 16);
    _roundRect(canvas, 0, 0, 48, 32, 16, _fill(const Color(0xFFFFE7D2), 0.96));
    final tailB = Path()
      ..moveTo(34, 30)
      ..lineTo(42, 40)
      ..lineTo(24, 32)
      ..close();
    canvas.drawPath(tailB, _fill(const Color(0xFFFFE7D2), 0.96));
    canvas.drawPath(
      _starPath(const Offset(24, 16.5), 8.5, 4),
      _fill(const Color(0xFFD9573F), 0.88),
    );
    canvas.restore();
  }

  void _bubbleShadow(Canvas canvas, double w, double h, double radius) {
    final shadow = Paint()
      ..color = const Color(0xFF8A5A2F).withOpacity(0.12)
      ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 5);
    canvas.drawRRect(
      RRect.fromRectAndRadius(
        Rect.fromLTWH(0, 5, w, h),
        Radius.circular(radius),
      ),
      shadow,
    );
  }

  Path _starPath(Offset center, double outer, double inner) {
    const points = 5;
    final path = Path();
    const step = math.pi / points;
    var angle = -math.pi / 2;
    for (var i = 0; i < points * 2; i++) {
      final radius = i.isEven ? outer : inner;
      final point = Offset(
        center.dx + math.cos(angle) * radius,
        center.dy + math.sin(angle) * radius,
      );
      if (i == 0) {
        path.moveTo(point.dx, point.dy);
      } else {
        path.lineTo(point.dx, point.dy);
      }
      angle += step;
    }
    path.close();
    return path;
  }

  void _paintDust(Canvas canvas) {
    const dots = [
      (332.0, 140.0, 2.0, 0.7),
      (356.0, 116.0, 1.5, 0.5),
      (392.0, 168.0, 2.2, 0.55),
      (428.0, 120.0, 1.6, 0.65),
      (482.0, 140.0, 2.0, 0.5),
      (580.0, 120.0, 1.8, 0.5),
      (226.0, 120.0, 2.0, 0.45),
      (120.0, 120.0, 1.6, 0.5),
    ];
    for (final dot in dots) {
      canvas.drawCircle(
        Offset(dot.$1, dot.$2),
        dot.$3,
        _fill(const Color(0xFFFFF6E4), dot.$4),
      );
    }
  }

  void _paintOverlays(Canvas canvas) {
    if (dusk) {
      final duskPaint = Paint()
        ..shader = ui.Gradient.linear(
          const Offset(0, 0),
          const Offset(0, 360),
          const [Color(0x24FFBC84), Color(0x38616796), Color(0x00616796)],
          const [0.0, 0.6, 1.0],
        );
      canvas.drawRect(const Rect.fromLTWH(0, 0, 720, 360), duskPaint);
    }
    if (colors.isDark) {
      canvas.drawRect(
        const Rect.fromLTWH(0, 0, 720, 360),
        _fill(const Color(0xFF0D0A08), 0.16),
      );
    }
    final mistPaint = Paint()
      ..shader = ui.Gradient.linear(
        const Offset(0, 286),
        const Offset(0, 360),
        [
          colors.card.withOpacity(0),
          colors.card.withOpacity(0.96),
          colors.card,
        ],
        const [0.0, 0.92, 1.0],
      );
    canvas.drawRect(const Rect.fromLTWH(0, 286, 720, 74), mistPaint);
  }

  @override
  bool shouldRepaint(covariant _HomeDioramaPainter oldDelegate) =>
      oldDelegate.colors != colors || oldDelegate.dusk != dusk;
}
