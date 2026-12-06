package com.example.smoke.lint.pmd;

import java.util.function.Predicate;
import org.apache.spark.sql.connector.expressions.filter.Predicate2;

class LinguisticPredicatesImported {
  Predicate<String> isA;
  Predicate isB;
  Predicate2 isC;
}
