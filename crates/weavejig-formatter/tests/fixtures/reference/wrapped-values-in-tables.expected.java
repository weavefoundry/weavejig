class A {
  void f() {
    Foo[] x = {
      new StructField(
              MetadataColumns.CHANGE_ORDINAL.name(),
              DataTypes.IntegerType,
              false,
              Metadata.empty()),
          new StructField(
              MetadataColumns.CHANGE_ORDINAL.name(),
              DataTypes.IntegerType,
              false,
              Metadata.empty()),
      new StructField(
              MetadataColumns.CHANGE_ORDINAL.name(),
              DataTypes.IntegerType,
              false,
              Metadata.empty()),
          new StructField(
              MetadataColumns.CHANGE_ORDINAL.name(), DataTypes.IntegerType, false, Metadata.empty())
    };
    Foo[] x = {
      new StructField(
              MetadataColumns.CHANGE_ORDINAL.name(),
              DataTypes.IntegerType,
              false,
              Metadata.empty()),
          a,
      new StructField(
              MetadataColumns.CHANGE_ORDINAL.name(),
              DataTypes.IntegerType,
              false,
              Metadata.empty()),
          b,
    };
    Foo[] x = {
      a,
          new StructField(
              MetadataColumns.CHANGE_ORDINAL.name(),
              DataTypes.IntegerType,
              false,
              Metadata.empty()),
      a,
          new StructField(
              MetadataColumns.CHANGE_ORDINAL.name(), DataTypes.IntegerType, false, Metadata.empty())
    };
    Foo[] x = {
      new StructField(
              MetadataColumns.CHANGE_ORDINAL.name(),
              DataTypes.IntegerType,
              false,
              Metadata.empty()),
          a, c,
      new StructField(
              MetadataColumns.CHANGE_ORDINAL.name(),
              DataTypes.IntegerType,
              false,
              Metadata.empty()),
          b, d
    };
    Foo[] x = {
      a,
      b,
      new StructField(
          MetadataColumns.CHANGE_ORDINAL.name(), DataTypes.IntegerType, false, Metadata.empty()),
      b
    };
    Foo[] x = {
      a.bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb()
              .cccccccccccccccccccccccccccccccc()
              .dddddddddddddddddd()
              .eeeeeeeeee(),
          b,
      a.bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb()
              .cccccccccccccccccccccccccccccccc()
              .dddddddddddddddddd()
              .eeeeeeeeee(),
          b
    };
  }
}
