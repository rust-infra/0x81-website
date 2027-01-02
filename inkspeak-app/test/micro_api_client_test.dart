import 'dart:convert';

import 'package:flutter_test/flutter_test.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:inkspeak_app/core/api_client.dart';
import 'package:inkspeak_app/core/i18n.dart';

void main() {
  test('microRequest sends headers and converts proto3 JSON keys', () async {
    late http.Request captured;
    final client = InkApiClient(
      baseUrl: 'https://api.example.test',
      authBase: 'https://auth.example.test',
      httpBase: 'https://media.example.test',
      getToken: () async => 'jwt-token',
      httpClient: MockClient((request) async {
        captured = request;
        return http.Response(
          jsonEncode({
            'card': {
              'id': 'card_1',
              'deckId': 'deck_1',
              'front': 'resilient',
              'back': 'able to recover',
              'createdAt': '2027-01-02T00:00:00Z',
              'updatedAt': '2027-01-02T00:00:00Z',
            },
            'result': {'errCode': 0, 'message': ''},
          }),
          200,
          headers: {'content-type': 'application/json'},
        );
      }),
    );

    final data = await client.microRequest(
      'micro-inkspeak-backend',
      'VocabularyService.CreateCard',
      body: {
        'deck_id': 'deck_1',
        'sentence_en': 'hello',
      },
    );

    expect(captured.url.toString(), 'https://api.example.test/api/v1');
    expect(captured.headers['Micro-Service'], 'micro-inkspeak-backend');
    expect(captured.headers['Micro-Method'], 'VocabularyService.CreateCard');
    expect(captured.headers['Authorization'], 'Bearer jwt-token');
    expect(captured.headers['Accept-Language'], currentLanguageCode);
    expect(
      jsonDecode(captured.body),
      {'deckId': 'deck_1', 'sentenceEn': 'hello'},
    );

    final card = data['card'] as Map<String, dynamic>;
    expect(card['deck_id'], 'deck_1');
    expect(card['created_at'], '2027-01-02T00:00:00Z');
  });

  test('microRequest maps non-zero result.errCode to ApiException', () async {
    final client = InkApiClient(
      baseUrl: 'https://api.example.test',
      authBase: 'https://auth.example.test',
      getToken: () async => 'jwt-token',
      httpClient: MockClient(
        (_) async => http.Response(
          jsonEncode({
            'result': {
              'errCode': 42900,
              'message': '请求过于频繁，请稍后再试',
              'fields': {'reason': 'rate_limited'},
            },
          }),
          200,
          headers: {'content-type': 'application/json'},
        ),
      ),
    );

    await expectLater(
      client.microRequest(
          'micro-inkspeak-backend', 'PodcastService.CreateClip'),
      throwsA(
        isA<ApiException>()
            .having((error) => error.status, 'status', 429)
            .having((error) => error.reason, 'reason', 'rate_limited')
            .having(
              (error) => error.message,
              'message',
              '请求过于频繁，请稍后再试',
            ),
      ),
    );
  });
}
