import 'dart:math' as math;

import 'package:flutter/material.dart';

import '../core/context_ext.dart';

class FoxAvatar extends StatelessWidget {
  const FoxAvatar({
    super.key,
    this.size = 40,
    this.showHeadset = false,
  });

  final double size;
  final bool showHeadset;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return SizedBox(
      width: size,
      height: size,
      child: DecoratedBox(
        decoration: BoxDecoration(
          color: c.amberSoft,
          shape: BoxShape.circle,
        ),
        child: CustomPaint(
          painter: _FoxPainter(
            showHeadset: showHeadset,
            dark: c.isDark,
          ),
        ),
      ),
    );
  }
}

class LearnerAvatar extends StatelessWidget {
  const LearnerAvatar({super.key, this.size = 32});

  final double size;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return Container(
      width: size,
      height: size,
      alignment: Alignment.center,
      decoration: BoxDecoration(
        color: c.skySoft,
        shape: BoxShape.circle,
      ),
      child: Icon(
        Icons.person_rounded,
        size: size * 0.56,
        color: c.skyDeep,
      ),
    );
  }
}

class _FoxPainter extends CustomPainter {
  const _FoxPainter({required this.showHeadset, required this.dark});

  final bool showHeadset;
  final bool dark;

  @override
  void paint(Canvas canvas, Size size) {
    final scale = size.shortestSide / 100;
    canvas.save();
    canvas.scale(scale);
    const orange = Color(0xFFE29A42);
    const orangeDeep = Color(0xFFC77A2E);
    const cream = Color(0xFFFFF3DE);
    const ink = Color(0xFF3A2A1B);
    const coral = Color(0xFFD9573F);

    final orangePaint = Paint()..color = orange;
    final deepPaint = Paint()..color = orangeDeep;
    final creamPaint = Paint()..color = cream;
    final inkPaint = Paint()..color = ink;
    final coralPaint = Paint()..color = coral.withOpacity(0.38);

    // Ears
    final leftEar = Path()
      ..moveTo(22, 18)
      ..lineTo(38, 38)
      ..lineTo(20, 48)
      ..close();
    final rightEar = Path()
      ..moveTo(78, 18)
      ..lineTo(62, 38)
      ..lineTo(80, 48)
      ..close();
    canvas.drawPath(leftEar, orangePaint);
    canvas.drawPath(rightEar, orangePaint);

    final leftInner = Path()
      ..moveTo(25, 24)
      ..lineTo(34, 38)
      ..lineTo(24, 43)
      ..close();
    final rightInner = Path()
      ..moveTo(75, 24)
      ..lineTo(66, 38)
      ..lineTo(76, 43)
      ..close();
    canvas.drawPath(leftInner, creamPaint);
    canvas.drawPath(rightInner, creamPaint);

    // Head
    canvas.drawOval(
      const Rect.fromLTRB(18, 34, 82, 88),
      orangePaint,
    );
    // Cheek fluff
    canvas.drawOval(const Rect.fromLTRB(12, 58, 32, 82), deepPaint);
    canvas.drawOval(const Rect.fromLTRB(68, 58, 88, 82), deepPaint);
    canvas.drawOval(const Rect.fromLTRB(18, 56, 82, 86), orangePaint);

    // Muzzle
    canvas.drawOval(const Rect.fromLTRB(30, 54, 70, 82), creamPaint);

    // Blush
    canvas.drawOval(const Rect.fromLTRB(21, 60, 32, 68), coralPaint);
    canvas.drawOval(const Rect.fromLTRB(68, 60, 79, 68), coralPaint);

    // Eyes
    canvas.drawCircle(const Offset(37, 54), 3.4, inkPaint);
    canvas.drawCircle(const Offset(63, 54), 3.4, inkPaint);
    canvas.drawCircle(const Offset(38.2, 52.8), 1.1, creamPaint);
    canvas.drawCircle(const Offset(64.2, 52.8), 1.1, creamPaint);

    // Nose + mouth
    canvas.drawOval(const Rect.fromLTRB(46.5, 60, 53.5, 65), inkPaint);
    final mouthPaint = Paint()
      ..color = ink
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.8
      ..strokeCap = StrokeCap.round;
    canvas.drawArc(
      const Rect.fromLTRB(41, 62, 50, 71),
      0.15,
      math.pi * 0.55,
      false,
      mouthPaint,
    );
    canvas.drawArc(
      const Rect.fromLTRB(50, 62, 59, 71),
      math.pi * 0.3,
      math.pi * 0.55,
      false,
      mouthPaint,
    );

    if (showHeadset) {
      final band = Paint()
        ..color = ink
        ..style = PaintingStyle.stroke
        ..strokeWidth = 3.5
        ..strokeCap = StrokeCap.round;
      canvas.drawArc(
        const Rect.fromLTRB(15, 22, 85, 84),
        math.pi * 1.03,
        math.pi * 0.94,
        false,
        band,
      );
      canvas.drawRRect(
        RRect.fromRectAndRadius(
          const Rect.fromLTRB(11, 50, 22, 72),
          const Radius.circular(5),
        ),
        inkPaint,
      );
      canvas.drawRRect(
        RRect.fromRectAndRadius(
          const Rect.fromLTRB(78, 50, 89, 72),
          const Radius.circular(5),
        ),
        inkPaint,
      );
      final mic = Paint()
        ..color = ink
        ..style = PaintingStyle.stroke
        ..strokeWidth = 2.2
        ..strokeCap = StrokeCap.round;
      canvas.drawLine(const Offset(54, 82), const Offset(68, 93), mic);
      canvas.drawCircle(const Offset(70, 94), 3.2, inkPaint);
    }
    canvas.restore();
  }

  @override
  bool shouldRepaint(covariant _FoxPainter oldDelegate) =>
      oldDelegate.showHeadset != showHeadset || oldDelegate.dark != dark;
}
