@interface D {
  Class<? extends ServerEndpointConfig.Configurator> configurator() default
      ServerEndpointConfig.Configurator.class;

  Class<? extends ServerEndpointConfig.Configurator> configurator() default
      ServerEndpointConfigConfigurator;

  Class<? extends ServerEndpointConfig.Configurator>[] configurator() default {
    ServerEndpointConfigConfigurator
  };

  Class<? extends ServerEndpointConfig.Configurator>[] configurator() default {
    ServerEndpointConfigConfigurator, ServerEndpointConfigConfigurator
  };

  Class<? extends ServerEndpointConfig.Configurator>[] configurator() default
      @FooBar(xxxxxxxxxxxxxxxxxxxxxxxx = yyyyyyyyyyyyyyyy);

  Class<? extends ServerEndpointConfig.Configurator> configurator() default
      "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx" + "y";

  @A
  Class<? extends ServerEndpointConfig.Configurator> configurator() default
      ServerEndpointConfig.Configurator.class;

  int x() default 1 + 2;
}
