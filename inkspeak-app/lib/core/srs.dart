import 'models.dart';

class SrsData {
  SrsData({
    required this.interval,
    required this.repetitions,
    required this.easeFactor,
    required this.dueDate,
    required this.status,
    this.lastReviewed,
  });

  int interval;
  int repetitions;
  double easeFactor;
  DateTime dueDate;
  DateTime? lastReviewed;
  String status;
}

SrsData defaultSrs() => SrsData(
      interval: 0,
      repetitions: 0,
      easeFactor: 2.5,
      dueDate: DateTime.now(),
      status: 'new',
    );

SrsData progressToSrs(CardProgress? progress) {
  if (progress == null) return defaultSrs();
  return SrsData(
    interval: progress.interval,
    repetitions: progress.repetitions,
    easeFactor: progress.easeFactor,
    dueDate: DateTime.tryParse(progress.dueDate) ?? DateTime.now(),
    lastReviewed: progress.lastReviewedAt == null
        ? null
        : DateTime.tryParse(progress.lastReviewedAt!),
    status: progress.srsStatus.isEmpty ? 'new' : progress.srsStatus,
  );
}

/// SM-2 spaced repetition, matching `moyan-app/src/lib/srs.ts`.
SrsData calculateSrs(SrsData srs, String rating) {
  final result = SrsData(
    interval: srs.interval,
    repetitions: srs.repetitions,
    easeFactor: srs.easeFactor,
    dueDate: srs.dueDate,
    lastReviewed: srs.lastReviewed,
    status: srs.status,
  );
  final oldEaseFactor = srs.easeFactor;
  final oldInterval = srs.interval;

  switch (rating) {
    case 'again':
      result.repetitions = 0;
      result.interval = 1;
      result.easeFactor = _atLeast(1.3, oldEaseFactor - 0.2);
      result.status = 'relearning';
      break;
    case 'hard':
      result.repetitions += 1;
      if (result.repetitions == 1) {
        result.interval = 1;
      } else if (result.repetitions == 2) {
        result.interval = 3;
      } else {
        result.interval = (oldInterval * 1.2).round();
      }
      result.easeFactor = _atLeast(1.3, oldEaseFactor - 0.15);
      result.status = 'review';
      break;
    case 'good':
      result.repetitions += 1;
      if (result.repetitions == 1) {
        result.interval = 1;
      } else if (result.repetitions == 2) {
        result.interval = 3;
      } else {
        result.interval = (oldInterval * oldEaseFactor).round();
      }
      result.status = 'review';
      break;
    case 'easy':
      result.repetitions += 1;
      if (result.repetitions == 1) {
        result.interval = 3;
      } else if (result.repetitions == 2) {
        result.interval = 5;
      } else {
        result.interval = (oldInterval * oldEaseFactor * 1.3).round();
      }
      result.easeFactor = oldEaseFactor + 0.15;
      result.status = 'review';
      break;
    default:
      break;
  }

  final now = DateTime.now();
  result.dueDate = now.add(Duration(days: result.interval));
  result.lastReviewed = now;
  return result;
}

double _atLeast(double min, double value) => value < min ? min : value;
