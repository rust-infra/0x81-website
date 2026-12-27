import 'package:flutter_test/flutter_test.dart';
import 'package:inkspeak_app/core/models.dart';
import 'package:inkspeak_app/core/srs.dart';

void main() {
  group('calculateSrs', () {
    test('again resets repetitions and enters relearning', () {
      final result = calculateSrs(
        SrsData(
          interval: 10,
          repetitions: 4,
          easeFactor: 2.5,
          dueDate: DateTime(2026),
          status: 'review',
        ),
        'again',
      );
      expect(result.repetitions, 0);
      expect(result.interval, 1);
      expect(result.easeFactor, closeTo(2.3, 0.001));
      expect(result.status, 'relearning');
    });

    test('good uses SM-2 intervals', () {
      var srs = defaultSrs();
      srs = calculateSrs(srs, 'good');
      expect(srs.interval, 1);
      expect(srs.repetitions, 1);
      srs = calculateSrs(srs, 'good');
      expect(srs.interval, 3);
      expect(srs.repetitions, 2);
      srs = calculateSrs(srs, 'good');
      expect(srs.interval, 8);
      expect(srs.status, 'review');
    });

    test('easy increases ease factor and uses longer intervals', () {
      final result = calculateSrs(defaultSrs(), 'easy');
      expect(result.interval, 3);
      expect(result.easeFactor, closeTo(2.65, 0.001));
      expect(result.status, 'review');
    });
  });

  test('progressToSrs maps CardProgress and null fallback', () {
    expect(progressToSrs(null).status, 'new');
    const progress = CardProgress(
      id: 'p',
      ownerUserId: 'u',
      cardId: 'c',
      srsStatus: 'review',
      interval: 5,
      repetitions: 2,
      easeFactor: 2.4,
      dueDate: '2026-12-25T00:00:00.000Z',
      lastReviewedAt: null,
      createdAt: '',
      updatedAt: '',
    );
    final srs = progressToSrs(progress);
    expect(srs.status, 'review');
    expect(srs.interval, 5);
    expect(srs.easeFactor, 2.4);
  });
}
