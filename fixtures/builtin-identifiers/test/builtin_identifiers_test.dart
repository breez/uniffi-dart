import 'package:test/test.dart';

import '../builtin_identifiers.dart';


// Every word keeps its name: Dart accepts built-in identifiers and contextual
// keywords as function, method, field, parameter and enum value names.
const words = [
  'abstract',
  'as',
  'async',
  'covariant',
  'deferred',
  'dynamic',
  'export',
  'extension',
  'external',
  'factory',
  'get',
  'hide',
  'implements',
  'import',
  'interface',
  'late',
  'library',
  'mixin',
  'on',
  'operator',
  'part',
  'required',
  'set',
  'show',
  'static',
  'sync',
  'typedef',
];

class DartCallbacks implements Callbacks {
  @override
  String abstract() => 'abstract';

  @override
  String as() => 'as';

  @override
  String async() => 'async';

  @override
  String covariant() => 'covariant';

  @override
  String deferred() => 'deferred';

  @override
  String dynamic() => 'dynamic';

  @override
  String export() => 'export';

  @override
  String extension() => 'extension';

  @override
  String external() => 'external';

  @override
  String factory() => 'factory';

  @override
  String get() => 'get';

  @override
  String hide() => 'hide';

  @override
  String implements() => 'implements';

  @override
  String import() => 'import';

  @override
  String interface() => 'interface';

  @override
  String late() => 'late';

  @override
  String library() => 'library';

  @override
  String mixin() => 'mixin';

  @override
  String on() => 'on';

  @override
  String operator() => 'operator';

  @override
  String part() => 'part';

  @override
  String required() => 'required';

  @override
  String set() => 'set';

  @override
  String show() => 'show';

  @override
  String static() => 'static';

  @override
  String sync() => 'sync';

  @override
  String typedef() => 'typedef';

  @override
  int sum(int abstract, int as, int async, int covariant, int deferred, int dynamic, int export, int extension, int external, int factory, int get, int hide, int implements, int import, int interface, int late, int library, int mixin, int on, int operator, int part, int required, int set, int show, int static, int sync, int typedef) =>
      abstract * 1 + as * 2 + async * 3 + covariant * 4 + deferred * 5 + dynamic * 6 + export * 7 + extension * 8 + external * 9 + factory * 10 + get * 11 + hide * 12 + implements * 13 + import * 14 + interface * 15 + late * 16 + library * 17 + mixin * 18 + on * 19 + operator * 20 + part * 21 + required * 22 + set * 23 + show * 24 + static * 25 + sync * 26 + typedef * 27;
}

class DartAsyncCallbacks implements AsyncCallbacks {
  @override
  Future<String> abstract() async => 'abstract';

  @override
  Future<String> as() async => 'as';

  @override
  Future<String> async() async => 'async';

  @override
  Future<String> covariant() async => 'covariant';

  @override
  Future<String> deferred() async => 'deferred';

  @override
  Future<String> dynamic() async => 'dynamic';

  @override
  Future<String> export() async => 'export';

  @override
  Future<String> extension() async => 'extension';

  @override
  Future<String> external() async => 'external';

  @override
  Future<String> factory() async => 'factory';

  @override
  Future<String> get() async => 'get';

  @override
  Future<String> hide() async => 'hide';

  @override
  Future<String> implements() async => 'implements';

  @override
  Future<String> import() async => 'import';

  @override
  Future<String> interface() async => 'interface';

  @override
  Future<String> late() async => 'late';

  @override
  Future<String> library() async => 'library';

  @override
  Future<String> mixin() async => 'mixin';

  @override
  Future<String> on() async => 'on';

  @override
  Future<String> operator() async => 'operator';

  @override
  Future<String> part() async => 'part';

  @override
  Future<String> required() async => 'required';

  @override
  Future<String> set() async => 'set';

  @override
  Future<String> show() async => 'show';

  @override
  Future<String> static() async => 'static';

  @override
  Future<String> sync() async => 'sync';

  @override
  Future<String> typedef() async => 'typedef';
}

void main() {
  test('top-level functions', () {
    final functions = <String, String Function()>{
      'abstract': abstract,
      'as': as,
      'async': async,
      'covariant': covariant,
      'deferred': deferred,
      'dynamic': dynamic,
      'export': export,
      'extension': extension,
      'external': external,
      'factory': factory,
      'get': get,
      'hide': hide,
      'implements': implements,
      'import': import,
      'interface': interface,
      'late': late,
      'library': library,
      'mixin': mixin,
      'on': on,
      'operator': operator,
      'part': part,
      'required': required,
      'set': set,
      'show': show,
      'static': static,
      'sync': sync,
      'typedef': typedef,
    };
    expect(functions.keys, words);
    functions.forEach((word, function) => expect(function(), word));
  });

  test('sync methods', () {
    final o = Words();
    addTearDown(o.dispose);
    final methods = <String, String Function()>{
      'abstract': o.abstract,
      'as': o.as,
      'async': o.async,
      'covariant': o.covariant,
      'deferred': o.deferred,
      'dynamic': o.dynamic,
      'export': o.export,
      'extension': o.extension,
      'external': o.external,
      'factory': o.factory,
      'get': o.get,
      'hide': o.hide,
      'implements': o.implements,
      'import': o.import,
      'interface': o.interface,
      'late': o.late,
      'library': o.library,
      'mixin': o.mixin,
      'on': o.on,
      'operator': o.operator,
      'part': o.part,
      'required': o.required,
      'set': o.set,
      'show': o.show,
      'static': o.static,
      'sync': o.sync,
      'typedef': o.typedef,
    };
    methods.forEach((word, method) => expect(method(), word));
  });

  test('async methods', () async {
    final o = AsyncWords();
    addTearDown(o.dispose);
    final methods = <String, Future<String> Function()>{
      'abstract': o.abstract,
      'as': o.as,
      'async': o.async,
      'covariant': o.covariant,
      'deferred': o.deferred,
      'dynamic': o.dynamic,
      'export': o.export,
      'extension': o.extension,
      'external': o.external,
      'factory': o.factory,
      'get': o.get,
      'hide': o.hide,
      'implements': o.implements,
      'import': o.import,
      'interface': o.interface,
      'late': o.late,
      'library': o.library,
      'mixin': o.mixin,
      'on': o.on,
      'operator': o.operator,
      'part': o.part,
      'required': o.required,
      'set': o.set,
      'show': o.show,
      'static': o.static,
      'sync': o.sync,
      'typedef': o.typedef,
    };
    for (final entry in methods.entries) {
      expect(await entry.value(), entry.key);
    }
  });

  test('named constructors, sync and async', () async {
    final built = <String, Built Function()>{
      'abstract': Built.abstract,
      'as': Built.as,
      'async': Built.async,
      'covariant': Built.covariant,
      'deferred': Built.deferred,
      'dynamic': Built.dynamic,
      'export': Built.export,
      'extension': Built.extension,
      'external': Built.external,
      'factory': Built.factory,
      'get': Built.get,
      'hide': Built.hide,
      'implements': Built.implements,
      'import': Built.import,
      'interface': Built.interface,
      'late': Built.late,
      'library': Built.library,
      'mixin': Built.mixin,
      'on': Built.on,
      'operator': Built.operator,
      'part': Built.part,
      'required': Built.required,
      'set': Built.set,
      'show': Built.show,
      'static': Built.static,
      'sync': Built.sync,
      'typedef': Built.typedef,
    };
    for (final entry in built.entries) {
      final o = entry.value();
      expect(o.by(), entry.key);
      o.dispose();
    }
    final asyncBuilt = <String, Future<AsyncBuilt> Function()>{
      'abstract': AsyncBuilt.abstract,
      'as': AsyncBuilt.as,
      'async': AsyncBuilt.async,
      'covariant': AsyncBuilt.covariant,
      'deferred': AsyncBuilt.deferred,
      'dynamic': AsyncBuilt.dynamic,
      'export': AsyncBuilt.export,
      'extension': AsyncBuilt.extension,
      'external': AsyncBuilt.external,
      'factory': AsyncBuilt.factory,
      'get': AsyncBuilt.get,
      'hide': AsyncBuilt.hide,
      'implements': AsyncBuilt.implements,
      'import': AsyncBuilt.import,
      'interface': AsyncBuilt.interface,
      'late': AsyncBuilt.late,
      'library': AsyncBuilt.library,
      'mixin': AsyncBuilt.mixin,
      'on': AsyncBuilt.on,
      'operator': AsyncBuilt.operator,
      'part': AsyncBuilt.part,
      'required': AsyncBuilt.required,
      'set': AsyncBuilt.set,
      'show': AsyncBuilt.show,
      'static': AsyncBuilt.static,
      'sync': AsyncBuilt.sync,
      'typedef': AsyncBuilt.typedef,
    };
    for (final entry in asyncBuilt.entries) {
      final o = await entry.value();
      expect(o.by(), entry.key);
      o.dispose();
    }
  });

  test('record fields', () {
    final fields = Fields(
      abstract: 1,
      as: 2,
      async: 3,
      covariant: 4,
      deferred: 5,
      dynamic: 6,
      export: 7,
      extension: 8,
      external: 9,
      factory: 10,
      get: 11,
      hide: 12,
      implements: 13,
      import: 14,
      interface: 15,
      late: 16,
      library: 17,
      mixin: 18,
      on: 19,
      operator: 20,
      part: 21,
      required: 22,
      set: 23,
      show: 24,
      static: 25,
      sync: 26,
      typedef: 27,
    );
    expect(fieldsSum(fields: fields), 378);
    final echoed = fieldsEcho(fields: fields);
    final values = <int>[
      echoed.abstract,
      echoed.as,
      echoed.async,
      echoed.covariant,
      echoed.deferred,
      echoed.dynamic,
      echoed.export,
      echoed.extension,
      echoed.external,
      echoed.factory,
      echoed.get,
      echoed.hide,
      echoed.implements,
      echoed.import,
      echoed.interface,
      echoed.late,
      echoed.library,
      echoed.mixin,
      echoed.on,
      echoed.operator,
      echoed.part,
      echoed.required,
      echoed.set,
      echoed.show,
      echoed.static,
      echoed.sync,
      echoed.typedef,
    ];
    expect(values, [for (var i = 1; i <= words.length; i++) i]);
  });

  test('arguments', () {
    expect(
      argumentsSum(
        abstract: 1,
        as: 2,
        async: 3,
        covariant: 4,
        deferred: 5,
        dynamic: 6,
        export: 7,
        extension: 8,
        external: 9,
        factory: 10,
        get: 11,
        hide: 12,
        implements: 13,
        import: 14,
        interface: 15,
        late: 16,
        library: 17,
        mixin: 18,
        on: 19,
        operator: 20,
        part: 21,
        required: 22,
        set: 23,
        show: 24,
        static: 25,
        sync: 26,
        typedef: 27,
      ),
      378,
    );
  });

  test('enum values and variant fields', () {
    expect(allWords().map((word) => word.name), words);
    for (final word in Word.values) {
      expect(wordName(word: word), word.name);
    }
    expect(wordName(word: Word.get), 'get');
    expect(wordName(word: Word.static), 'static');
    final holder = FieldsHolder(
      abstract: 1,
      as: 2,
      async: 3,
      covariant: 4,
      deferred: 5,
      dynamic: 6,
      export: 7,
      extension: 8,
      external: 9,
      factory: 10,
      get: 11,
      hide: 12,
      implements: 13,
      import: 14,
      interface: 15,
      late: 16,
      library: 17,
      mixin: 18,
      on: 19,
      operator: 20,
      part: 21,
      required: 22,
      set: 23,
      show: 24,
      static: 25,
      sync: 26,
      typedef: 27,
    );
    expect(holderSum(holder: holder), 378);
    expect(holder.external, 9);
    expect(holderSum(holder: SetHolder(5)), 5);
    expect(holderSum(holder: ExternalHolder(6)), 6);
  });

  test('callback interface methods and arguments', () {
    expect(callCallbacks(callbacks: DartCallbacks()), words);
    expect(callCallbackSum(callbacks: DartCallbacks()), 6930);
  });

  test('async foreign trait methods', () async {
    expect(await callAsyncCallbacks(callbacks: DartAsyncCallbacks()), words);
  });

  test('reserved words and Function stay escaped', () {
    final function = Function_(class_: 1, await_: 2, default_: 3, yield_: 4);
    expect(functionSum(function: function), 10);
    expect(reservedName(reserved: Reserved.class_), 'class');
    expect(reservedName(reserved: Reserved.new_), 'new');
    expect(reservedName(reserved: Reserved.default_), 'default');
  });
}
