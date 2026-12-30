import 'package:flutter_test/flutter_test.dart';
import 'package:inkspeak_app/core/models.dart';
import 'package:inkspeak_app/core/study_queue_cache.dart';
import 'package:shared_preferences/shared_preferences.dart';

void main() {
  setUp(() {
    SharedPreferences.setMockInitialValues({});
  });

  test('study queue cache round-trips and isolates environment and user',
      () async {
    const queue = StudyQueue(
      cards: [
        StudyCard(
          card: VocabCard(
            id: 'card_1',
            deckId: 'deck_1',
            front: 'concurrency',
            back: '并发',
            pronunciation: '/kənˈkʌrənsi/',
            tags: ['system'],
            examples: [
              CardExample(
                id: 'ex_1',
                sentenceEn: 'Concurrency is hard.',
                translationZh: '并发很难。',
              ),
            ],
            createdAt: '2026-01-01T00:00:00Z',
            updatedAt: '2026-01-01T00:00:00Z',
          ),
          progress: CardProgress(
            id: 'progress_1',
            ownerUserId: 'user_1',
            cardId: 'card_1',
            srsStatus: 'review',
            interval: 3,
            repetitions: 2,
            easeFactor: 2.5,
            dueDate: '2026-01-02T00:00:00Z',
            lastReviewedAt: null,
            createdAt: '2026-01-01T00:00:00Z',
            updatedAt: '2026-01-01T00:00:00Z',
          ),
        ),
      ],
      dueCount: 1,
      newCount: 0,
      totalCards: 1,
      todayReviewed: 4,
    );

    await StudyQueueCache.save(
      environment: 'dev',
      userId: 'user_1',
      queue: queue,
    );

    final loaded = await StudyQueueCache.load(
      environment: 'dev',
      userId: 'user_1',
    );
    expect(loaded, isNotNull);
    expect(loaded!.dueCount, 1);
    expect(loaded.todayReviewed, 4);
    expect(loaded.cards.single.card.front, 'concurrency');
    expect(loaded.cards.single.card.examples.single.sentenceEn,
        'Concurrency is hard.');
    expect(loaded.cards.single.progress?.srsStatus, 'review');

    expect(
      await StudyQueueCache.load(environment: 'production', userId: 'user_1'),
      isNull,
    );
    expect(
      await StudyQueueCache.load(environment: 'dev', userId: 'user_2'),
      isNull,
    );
  });
}
