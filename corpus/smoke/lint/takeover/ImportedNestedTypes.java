package com.example.smoke.lint.takeover;

import java.util.Map;
import java.util.Map.Entry;
import java.util.List;

class ImportedNestedTypes1 { Map.Entry<String, String> e; }

class ImportedNestedTypes9 { Outer.Map.Entry<String, String> e; Map<String, String>.Entry<String, String> f; Outer.List<String> g; }

class ImportedNestedTypes4 { Object e = new Map.Entry<String, String>() { }; }

class ImportedNestedTypes5 { Object e = (Map.Entry<String, String>) null; }

class ImportedNestedTypes6 { void f(Object o) { if (o instanceof Map.Entry<?, ?> x) { } } }
